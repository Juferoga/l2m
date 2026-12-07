use std::collections::HashMap;
use std::fmt::Debug;
use std::sync::LazyLock;
use std::time::{Instant, SystemTime};

use opentelemetry::logs::{AnyValue, LogRecord, Logger, LoggerProvider, Severity};
use opentelemetry::propagation::TextMapPropagator;
use opentelemetry::trace::{Span, SpanId, Status, TraceContextExt, TraceFlags, TraceId, Tracer};
use opentelemetry::{Context, KeyValue, global};
use opentelemetry_otlp::WithExportConfig;
use opentelemetry_sdk::Resource;
use opentelemetry_sdk::logs::SdkLoggerProvider;
use opentelemetry_sdk::propagation::TraceContextPropagator;
use opentelemetry_sdk::trace::SdkTracerProvider;
use prometheus::{
    Encoder, Histogram, HistogramOpts, HistogramVec, IntCounterVec, IntGauge, Opts, Registry,
    TextEncoder,
};
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id};
use tracing::{Event, Level, Subscriber};
use tracing_subscriber::Layer;
use tracing_subscriber::layer;
use tracing_subscriber::registry::LookupSpan;

use crate::config::Config;
use crate::model::{JobStatus, SourceLanguage, TargetLanguage};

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

const FINISHED: [JobStatus; 2] = [JobStatus::Done, JobStatus::Failed];

fn prime_jobs(jobs: &IntCounterVec) {
    for status in FINISHED {
        for source in SourceLanguage::ALL {
            for target in TargetLanguage::ALL {
                jobs.with_label_values(&[status.as_str(), source.as_str(), target.as_str()]);
            }
        }
    }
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
        let jobs = counter_vec(
            &registry,
            "jobs_total",
            "Traducciones terminadas",
            &["status", "source", "target"],
        );
        prime_jobs(&jobs);
        Self {
            jobs,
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

fn resource(config: &Config) -> Resource {
    Resource::builder()
        .with_service_name(config.service_name.clone())
        .with_attribute(KeyValue::new(
            "deployment.environment",
            config.environment.clone(),
        ))
        .build()
}

pub fn start_tracing(config: &Config) -> Option<SdkTracerProvider> {
    global::set_text_map_propagator(TraceContextPropagator::new());
    let endpoint = config.otlp_endpoint.as_ref()?;
    let exporter = opentelemetry_otlp::SpanExporter::builder()
        .with_http()
        .with_endpoint(format!("{}/v1/traces", endpoint.trim_end_matches('/')))
        .build()
        .ok()?;
    let provider = SdkTracerProvider::builder()
        .with_batch_exporter(exporter)
        .with_resource(resource(config))
        .build();
    global::set_tracer_provider(provider.clone());
    Some(provider)
}

pub fn logs_otlp_enabled() -> bool {
    switched_on(std::env::var("L2M_LOGS_OTLP").ok().as_deref())
}

fn switched_on(value: Option<&str>) -> bool {
    value.is_some_and(|value| value.trim().eq_ignore_ascii_case("true"))
}

pub fn start_logs(config: &Config, enabled: bool) -> Option<SdkLoggerProvider> {
    if !enabled {
        return None;
    }
    let endpoint = config.otlp_endpoint.as_ref()?;
    let exporter = opentelemetry_otlp::LogExporter::builder()
        .with_http()
        .with_endpoint(format!("{}/v1/logs", endpoint.trim_end_matches('/')))
        .build()
        .ok()?;
    Some(
        SdkLoggerProvider::builder()
            .with_batch_exporter(exporter)
            .with_resource(resource(config))
            .build(),
    )
}

pub fn otlp_logs<P: LoggerProvider>(provider: &P) -> OtlpLogs<P::Logger> {
    OtlpLogs {
        logger: provider.logger("migrador-worker"),
    }
}

pub struct OtlpLogs<L> {
    logger: L,
}

struct Ids(TraceId, SpanId);

#[derive(Default)]
struct IdFields {
    trace_id: Option<TraceId>,
    span_id: Option<SpanId>,
}

impl Visit for IdFields {
    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        let text = format!("{value:?}");
        match field.name() {
            "trace_id" => self.trace_id = TraceId::from_hex(&text).ok(),
            "span_id" => self.span_id = SpanId::from_hex(&text).ok(),
            _ => {}
        }
    }
}

struct Fields<'a, R> {
    record: &'a mut R,
}

impl<R: LogRecord> Fields<'_, R> {
    fn put(&mut self, field: &Field, value: AnyValue) {
        if field.name() == "message" {
            self.record.set_body(value);
        } else {
            self.record.add_attribute(field.name(), value);
        }
    }
}

impl<R: LogRecord> Visit for Fields<'_, R> {
    fn record_str(&mut self, field: &Field, value: &str) {
        self.put(field, AnyValue::from(value.to_string()));
    }

    fn record_i64(&mut self, field: &Field, value: i64) {
        self.put(field, AnyValue::from(value));
    }

    fn record_u64(&mut self, field: &Field, value: u64) {
        self.put(
            field,
            AnyValue::from(i64::try_from(value).unwrap_or(i64::MAX)),
        );
    }

    fn record_f64(&mut self, field: &Field, value: f64) {
        self.put(field, AnyValue::from(value));
    }

    fn record_bool(&mut self, field: &Field, value: bool) {
        self.put(field, AnyValue::from(value));
    }

    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        self.put(field, AnyValue::from(format!("{value:?}")));
    }
}

fn severity(level: &Level) -> (Severity, &'static str) {
    match *level {
        Level::ERROR => (Severity::Error, "ERROR"),
        Level::WARN => (Severity::Warn, "WARN"),
        Level::INFO => (Severity::Info, "INFO"),
        Level::DEBUG => (Severity::Debug, "DEBUG"),
        Level::TRACE => (Severity::Trace, "TRACE"),
    }
}

fn own_noise(target: &str) -> bool {
    ["opentelemetry", "reqwest", "hyper", "h2"]
        .iter()
        .any(|prefix| target.starts_with(prefix))
}

impl<S, L> Layer<S> for OtlpLogs<L>
where
    S: Subscriber + for<'a> LookupSpan<'a>,
    L: Logger + Send + Sync + 'static,
{
    fn on_new_span(&self, attrs: &Attributes<'_>, id: &Id, ctx: layer::Context<'_, S>) {
        let mut fields = IdFields::default();
        attrs.record(&mut fields);
        if let (Some(trace_id), Some(span_id), Some(span)) =
            (fields.trace_id, fields.span_id, ctx.span(id))
        {
            span.extensions_mut().insert(Ids(trace_id, span_id));
        }
    }

    fn on_event(&self, event: &Event<'_>, ctx: layer::Context<'_, S>) {
        let metadata = event.metadata();
        if own_noise(metadata.target()) {
            return;
        }
        let mut record = self.logger.create_log_record();
        let (number, text) = severity(metadata.level());
        record.set_severity_number(number);
        record.set_severity_text(text);
        record.set_target(metadata.target().to_string());
        let now = SystemTime::now();
        record.set_timestamp(now);
        record.set_observed_timestamp(now);
        event.record(&mut Fields {
            record: &mut record,
        });
        let ids = ctx.event_scope(event).and_then(|scope| {
            scope
                .into_iter()
                .find_map(|span| span.extensions().get::<Ids>().map(|ids| (ids.0, ids.1)))
        });
        if let Some((trace_id, span_id)) = ids {
            record.set_trace_context(trace_id, span_id, Some(TraceFlags::SAMPLED));
        }
        self.logger.emit(record);
    }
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

    use opentelemetry::logs::{AnyValue, Severity};
    use opentelemetry_sdk::logs::{InMemoryLogExporter, SdkLogRecord, SdkLoggerProvider};
    use tracing_subscriber::layer::SubscriberExt;

    use super::{METRICS, log_span, otlp_logs, start_logs, switched_on};
    use crate::config::Config;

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
    fn otlp_logs_carry_the_trace_ids_and_fields() {
        let exporter = InMemoryLogExporter::default();
        let provider = SdkLoggerProvider::builder()
            .with_simple_exporter(exporter.clone())
            .build();
        let cx = Context::new().with_remote_span_context(SpanContext::new(
            TraceId::from_hex("0af7651916cd43dd8448eb211c80319c").unwrap(),
            SpanId::from_hex("b7ad6b7169203331").unwrap(),
            TraceFlags::SAMPLED,
            true,
            TraceState::default(),
        ));
        let subscriber = tracing_subscriber::registry().with(otlp_logs(&provider));
        tracing::subscriber::with_default(subscriber, || {
            let _entered = log_span(&cx).entered();
            tracing::warn!(
                job = "20261206-0123456789abcdef",
                ms = 12u64,
                "traducción terminada"
            );
            tracing::debug!(target: "opentelemetry_sdk", "ruido propio");
        });
        let logs = exporter.get_emitted_logs().unwrap();
        assert_eq!(logs.len(), 1);
        let record = &logs[0].record;
        let ids = record.trace_context().unwrap();
        assert_eq!(ids.trace_id.to_string(), "0af7651916cd43dd8448eb211c80319c");
        assert_eq!(ids.span_id.to_string(), "b7ad6b7169203331");
        assert_eq!(record.severity_number(), Some(Severity::Warn));
        assert_eq!(
            record.body(),
            Some(&AnyValue::from("traducción terminada".to_string()))
        );
        let attributes: Vec<String> = record
            .attributes_iter()
            .map(|(key, value)| format!("{key}={value:?}"))
            .collect();
        assert!(
            attributes
                .iter()
                .any(|a| a.starts_with("job=") && a.contains("20261206-0123456789abcdef")),
            "{attributes:?}"
        );
        assert!(
            attributes.iter().any(|a| a.starts_with("ms=")),
            "{attributes:?}"
        );
    }

    #[test]
    fn otlp_logs_without_context_have_no_ids() {
        let exporter = InMemoryLogExporter::default();
        let provider = SdkLoggerProvider::builder()
            .with_simple_exporter(exporter.clone())
            .build();
        let subscriber = tracing_subscriber::registry().with(otlp_logs(&provider));
        tracing::subscriber::with_default(subscriber, || {
            let _entered = log_span(&Context::new()).entered();
            tracing::info!("worker listo");
        });
        let logs = exporter.get_emitted_logs().unwrap();
        assert_eq!(logs.len(), 1);
        assert!(logs[0].record.trace_context().is_none());
        assert_eq!(logs[0].record.severity_number(), Some(Severity::Info));
    }

    fn captured(emit: impl FnOnce()) -> Vec<SdkLogRecord> {
        let exporter = InMemoryLogExporter::default();
        let provider = SdkLoggerProvider::builder()
            .with_simple_exporter(exporter.clone())
            .build();
        let subscriber = tracing_subscriber::registry().with(otlp_logs(&provider));
        tracing::subscriber::with_default(subscriber, emit);
        exporter
            .get_emitted_logs()
            .unwrap()
            .into_iter()
            .map(|log| log.record)
            .collect()
    }

    fn attribute(record: &SdkLogRecord, name: &str) -> Option<AnyValue> {
        record
            .attributes_iter()
            .find(|(key, _)| key.as_str() == name)
            .map(|(_, value)| value.clone())
    }

    #[test]
    fn otlp_logs_map_every_level() {
        let records = captured(|| {
            tracing::error!("e");
            tracing::warn!("w");
            tracing::info!("i");
            tracing::debug!("d");
            tracing::trace!("t");
        });
        let levels: Vec<_> = records
            .iter()
            .map(|record| (record.severity_number(), record.severity_text()))
            .collect();
        assert_eq!(
            levels,
            vec![
                (Some(Severity::Error), Some("ERROR")),
                (Some(Severity::Warn), Some("WARN")),
                (Some(Severity::Info), Some("INFO")),
                (Some(Severity::Debug), Some("DEBUG")),
                (Some(Severity::Trace), Some("TRACE")),
            ]
        );
    }

    #[test]
    fn otlp_logs_keep_the_field_types() {
        let records = captured(|| {
            tracing::info!(
                texto = "hola",
                negativo = -3i64,
                grande = u64::MAX,
                real = 1.5f64,
                activo = true,
                lista = ?vec![1, 2],
                "campos"
            );
        });
        let record = &records[0];
        assert_eq!(
            attribute(record, "texto"),
            Some(AnyValue::from("hola".to_string()))
        );
        assert_eq!(attribute(record, "negativo"), Some(AnyValue::from(-3i64)));
        assert_eq!(attribute(record, "grande"), Some(AnyValue::from(i64::MAX)));
        assert_eq!(attribute(record, "real"), Some(AnyValue::from(1.5f64)));
        assert_eq!(attribute(record, "activo"), Some(AnyValue::from(true)));
        assert_eq!(
            attribute(record, "lista"),
            Some(AnyValue::from("[1, 2]".to_string()))
        );
        assert_eq!(record.target().map(|t| t.as_ref()), Some(module_path!()));
    }

    #[test]
    fn otlp_logs_skip_the_exporter_noise() {
        let records = captured(|| {
            tracing::error!(target: "opentelemetry_otlp", "fallo");
            tracing::error!(target: "reqwest::connect", "fallo");
            tracing::error!(target: "hyper_util", "fallo");
            tracing::error!(target: "h2::proto", "fallo");
            tracing::error!(target: "migrador_worker::worker", "propio");
        });
        assert_eq!(records.len(), 1);
        assert_eq!(
            records[0].body(),
            Some(&AnyValue::from("propio".to_string()))
        );
    }

    #[test]
    fn otlp_logs_ignore_spans_with_bad_ids() {
        let records = captured(|| {
            let _entered =
                tracing::info_span!("otel", trace_id = "nada", span_id = "b7ad6b7169203331")
                    .entered();
            tracing::info!("sin ids");
        });
        assert!(records[0].trace_context().is_none());
    }

    #[test]
    fn the_switch_only_takes_true() {
        assert!(switched_on(Some("true")));
        assert!(switched_on(Some(" TRUE ")));
        assert!(!switched_on(Some("false")));
        assert!(!switched_on(Some("1")));
        assert!(!switched_on(None));
    }

    #[test]
    fn start_logs_needs_the_switch_and_an_endpoint() {
        let mut config = Config::from_env();
        config.otlp_endpoint = None;
        assert!(start_logs(&config, true).is_none());
        config.otlp_endpoint = Some("http://127.0.0.1:9/".into());
        assert!(start_logs(&config, false).is_none());
        let provider = start_logs(&config, true).expect("proveedor");
        assert!(provider.shutdown().is_ok());
    }

    #[test]
    fn jobs_series_start_at_zero() {
        let jobs = prometheus::IntCounterVec::new(
            prometheus::Opts::new("jobs_total", "prueba"),
            &["status", "source", "target"],
        )
        .expect("counter");
        super::prime_jobs(&jobs);
        for status in ["done", "failed"] {
            for source in ["cobol", "delphi"] {
                for target in ["java", "node", "python", "go", "rust"] {
                    let series = jobs
                        .get_metric_with_label_values(&[status, source, target])
                        .expect("serie");
                    assert_eq!(series.get(), 0, "{status} {source} {target}");
                }
            }
        }
        let families = prometheus::core::Collector::collect(&jobs);
        assert_eq!(families[0].get_metric().len(), 20);
    }

    #[test]
    fn metrics_expose_every_jobs_series() {
        let text = METRICS.render();
        assert!(
            text.contains("# TYPE migrador_jobs_total counter"),
            "{text}"
        );
        assert!(
            text.contains(
                "migrador_jobs_total{source=\"delphi\",status=\"failed\",target=\"rust\"}"
            ),
            "{text}"
        );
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
