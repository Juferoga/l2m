use std::collections::HashMap;
use std::sync::LazyLock;
use std::time::{Instant, SystemTime};

use opentelemetry::propagation::TextMapPropagator;
use opentelemetry::trace::{Span, Status, TraceContextExt, Tracer};
use opentelemetry::{Context, KeyValue, global};
use opentelemetry_otlp::WithExportConfig;
use opentelemetry_sdk::Resource;
use opentelemetry_sdk::propagation::TraceContextPropagator;
use opentelemetry_sdk::trace::SdkTracerProvider;
use prometheus::{
    Encoder, Histogram, HistogramOpts, HistogramVec, IntCounterVec, IntGauge, Opts, Registry,
    TextEncoder,
};

use crate::config::Config;

pub struct Metrics {
    pub registry: Registry,
    pub jobs: IntCounterVec,
    pub jobs_in_flight: IntGauge,
    pub queue_depth: IntGauge,
    pub dlq_depth: IntGauge,
    pub job_duration: HistogramVec,
    pub phase_duration: HistogramVec,
    pub rules_applied: IntCounterVec,
    pub warnings: IntCounterVec,
    pub lines_processed: IntCounterVec,
    pub coverage: Histogram,
    pub cache_requests: IntCounterVec,
    pub db_duration: HistogramVec,
    pub jobs_skipped: IntCounterVec,
}

const DURATION_BUCKETS: &[f64] = &[
    0.001, 0.0025, 0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0, 10.0,
];
const DB_BUCKETS: &[f64] = &[0.0005, 0.001, 0.0025, 0.005, 0.01, 0.025, 0.05, 0.1, 0.25];
const COVERAGE_BUCKETS: &[f64] = &[0.1, 0.25, 0.5, 0.6, 0.7, 0.8, 0.9, 0.95, 0.99, 1.0];

fn counter_vec(registry: &Registry, name: &str, help: &str, labels: &[&str]) -> IntCounterVec {
    let metric = IntCounterVec::new(Opts::new(name, help), labels).expect("counter");
    registry
        .register(Box::new(metric.clone()))
        .expect("register");
    metric
}

fn histogram_vec(
    registry: &Registry,
    name: &str,
    help: &str,
    labels: &[&str],
    buckets: &[f64],
) -> HistogramVec {
    let metric = HistogramVec::new(
        HistogramOpts::new(name, help).buckets(buckets.to_vec()),
        labels,
    )
    .expect("histogram");
    registry
        .register(Box::new(metric.clone()))
        .expect("register");
    metric
}

impl Metrics {
    fn new() -> Self {
        let registry = Registry::new_custom(Some("migrador".into()), None).expect("registry");
        let jobs_in_flight =
            IntGauge::new("jobs_in_flight", "Traducciones en ejecución").expect("gauge");
        let queue_depth =
            IntGauge::new("queue_depth", "Mensajes en el stream de trabajos").expect("gauge");
        let dlq_depth = IntGauge::new("dlq_depth", "Mensajes en la DLQ").expect("gauge");
        let coverage = Histogram::with_opts(
            HistogramOpts::new(
                "coverage_ratio",
                "Cobertura de sentencias traducidas por job",
            )
            .buckets(COVERAGE_BUCKETS.to_vec()),
        )
        .expect("histogram");
        for metric in [&jobs_in_flight, &queue_depth, &dlq_depth] {
            registry
                .register(Box::new(metric.clone()))
                .expect("register");
        }
        registry
            .register(Box::new(coverage.clone()))
            .expect("register");
        Self {
            jobs: counter_vec(
                &registry,
                "jobs_total",
                "Traducciones terminadas",
                &["status", "source", "target"],
            ),
            job_duration: histogram_vec(
                &registry,
                "job_duration_seconds",
                "Duración total del job",
                &["status"],
                DURATION_BUCKETS,
            ),
            phase_duration: histogram_vec(
                &registry,
                "phase_duration_seconds",
                "Duración por fase del motor",
                &["phase"],
                DURATION_BUCKETS,
            ),
            rules_applied: counter_vec(
                &registry,
                "rules_applied_total",
                "Reglas de traducción aplicadas",
                &["rule"],
            ),
            warnings: counter_vec(&registry, "warnings_total", "Warnings emitidos", &["code"]),
            jobs_skipped: counter_vec(
                &registry,
                "jobs_skipped_total",
                "Mensajes confirmados sin procesar (duplicados o lease ajeno)",
                &["reason"],
            ),
            lines_processed: counter_vec(
                &registry,
                "lines_processed_total",
                "Líneas leídas y generadas",
                &["direction"],
            ),
            cache_requests: counter_vec(
                &registry,
                "cache_requests_total",
                "Consultas a caché",
                &["cache", "result"],
            ),
            db_duration: histogram_vec(
                &registry,
                "db_operation_duration_seconds",
                "Latencia de base de datos",
                &["operation"],
                DB_BUCKETS,
            ),
            registry,
            jobs_in_flight,
            queue_depth,
            dlq_depth,
            coverage,
        }
    }

    pub fn render(&self) -> String {
        let mut buffer = Vec::new();
        TextEncoder::new()
            .encode(&self.registry.gather(), &mut buffer)
            .expect("encode");
        String::from_utf8(buffer).unwrap_or_default()
    }

    pub fn time_db(&self, operation: &str, started: Instant) {
        self.db_duration
            .with_label_values(&[operation])
            .observe(started.elapsed().as_secs_f64());
    }
}

pub static METRICS: LazyLock<Metrics> = LazyLock::new(Metrics::new);

pub fn start_tracing(config: &Config) -> Option<SdkTracerProvider> {
    global::set_text_map_propagator(TraceContextPropagator::new());
    let endpoint = config.otlp_endpoint.as_ref()?;
    let exporter = opentelemetry_otlp::SpanExporter::builder()
        .with_http()
        .with_endpoint(format!("{}/v1/traces", endpoint.trim_end_matches('/')))
        .build()
        .ok()?;
    let resource = Resource::builder()
        .with_service_name(config.service_name.clone())
        .with_attribute(KeyValue::new(
            "deployment.environment",
            config.environment.clone(),
        ))
        .build();
    let provider = SdkTracerProvider::builder()
        .with_batch_exporter(exporter)
        .with_resource(resource)
        .build();
    global::set_tracer_provider(provider.clone());
    Some(provider)
}

pub fn extract_parent(traceparent: Option<&str>) -> Context {
    let mut carrier = HashMap::new();
    if let Some(value) = traceparent {
        carrier.insert("traceparent".to_string(), value.to_string());
    }
    TraceContextPropagator::new().extract(&carrier)
}

pub fn child(parent: &Context, name: String, attributes: Vec<KeyValue>) -> Context {
    let tracer = global::tracer("migrador-worker");
    let mut span = tracer.start_with_context(name, parent);
    for attribute in attributes {
        span.set_attribute(attribute);
    }
    parent.with_span(span)
}

pub fn timed_child(
    parent: &Context,
    name: String,
    start: SystemTime,
    end: SystemTime,
    attributes: Vec<KeyValue>,
) {
    let tracer = global::tracer("migrador-worker");
    let mut span = tracer
        .span_builder(name)
        .with_start_time(start)
        .with_attributes(attributes)
        .start_with_context(&tracer, parent);
    span.end_with_timestamp(end);
}

pub fn fail(cx: &Context, message: &str) {
    cx.span().set_status(Status::error(message.to_string()));
}

pub fn end(cx: &Context) {
    cx.span().end();
}

pub fn log_span(cx: &Context) -> tracing::Span {
    let span_context = cx.span().span_context().clone();
    if !span_context.is_valid() {
        return tracing::Span::none();
    }
    tracing::info_span!(
        "otel",
        trace_id = %span_context.trace_id(),
        span_id = %span_context.span_id()
    )
}

pub fn trace_id(cx: &Context) -> Option<String> {
    let span_context = cx.span().span_context().clone();
    span_context
        .is_valid()
        .then(|| span_context.trace_id().to_string())
}

#[cfg(test)]
mod tests {
    use std::io::Write;
    use std::sync::{Arc, Mutex};

    use opentelemetry::Context;
    use opentelemetry::trace::{
        SpanContext, SpanId, TraceContextExt, TraceFlags, TraceId, TraceState,
    };

    use super::{METRICS, log_span};

    #[derive(Clone, Default)]
    struct Buffer(Arc<Mutex<Vec<u8>>>);

    impl Write for Buffer {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    fn logged(cx: &Context) -> String {
        let buffer = Buffer::default();
        let writer = buffer.clone();
        let subscriber = tracing_subscriber::fmt()
            .json()
            .with_writer(move || writer.clone())
            .finish();
        tracing::subscriber::with_default(subscriber, || {
            let _entered = log_span(cx).entered();
            tracing::info!(job = "20261206-0123456789abcdef", "traducción terminada");
        });
        String::from_utf8(buffer.0.lock().unwrap().clone()).unwrap()
    }

    #[test]
    fn log_lines_carry_the_otel_ids() {
        let cx = Context::new().with_remote_span_context(SpanContext::new(
            TraceId::from_hex("0af7651916cd43dd8448eb211c80319c").unwrap(),
            SpanId::from_hex("b7ad6b7169203331").unwrap(),
            TraceFlags::SAMPLED,
            true,
            TraceState::default(),
        ));
        let line = logged(&cx);
        assert!(
            line.contains(r#""trace_id":"0af7651916cd43dd8448eb211c80319c""#),
            "{line}"
        );
        assert!(line.contains(r#""span_id":"b7ad6b7169203331""#), "{line}");
    }

    #[test]
    fn without_context_there_are_no_ids() {
        let line = logged(&Context::new());
        assert!(line.contains("traducción terminada"), "{line}");
        assert!(!line.contains("trace_id"), "{line}");
    }

    #[test]
    fn exposes_the_dlq_depth_gauge() {
        METRICS.dlq_depth.set(3);
        let text = METRICS.render();
        assert!(text.contains("# TYPE migrador_dlq_depth gauge"), "{text}");
        assert!(text.contains("migrador_dlq_depth 3"), "{text}");
        assert!(text.contains("migrador_queue_depth"), "{text}");
    }
}
