use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::Result;
use opentelemetry::KeyValue;
use opentelemetry::trace::TraceContextExt;
use serde::Serialize;
use serde::de::DeserializeOwned;
use sha2::{Digest, Sha256};
use tokio::sync::{OwnedSemaphorePermit, Semaphore, watch};
use tracing::Instrument;

use crate::config::Config;
use crate::engine::project::{self, ProjectRequest, ProjectTranslation};
use crate::engine::{self, EngineError, Options, Phase, PhaseRecord, Request, Translation};
use crate::model::{
    CachedProject, CachedResult, DisplayMode, ENGINE_VERSION, Job, JobMetrics, JobResult,
    JobStatus, ProjectEntry, ProjectFile, ProjectJob, ProjectMetrics, ProjectResult, RuleUsage,
    Severity, SourceLanguage, TargetLanguage,
};
use crate::store::{Event, Finish, ProjectFinish, Store, Table};
use crate::telemetry::{self, METRICS};
use crate::valkey::{Message, PROJECT_RESULT_PREFIX, RESULT_PREFIX, SUMMARY_KEY, Valkey};

const MAX_WARNING_EVENTS: usize = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunOutcome {
    Processed,
    Missing,
    Finished,
    Leased,
}

impl RunOutcome {
    pub fn skip_reason(self) -> Option<&'static str> {
        match self {
            RunOutcome::Processed => None,
            RunOutcome::Missing => Some("missing"),
            RunOutcome::Finished => Some("finished"),
            RunOutcome::Leased => Some("leased"),
        }
    }
}

pub struct Pipeline {
    pub config: Arc<Config>,
    pub store: Store,
    pub valkey: Valkey,
}

pub fn cache_key(source: &str, target: &str, code: &str, display: DisplayMode) -> String {
    let mut hasher = Sha256::new();
    hasher.update(
        format!(
            "{ENGINE_VERSION}|{source}|{target}|{code}{}",
            display.cache_suffix()
        )
        .as_bytes(),
    );
    hex::encode(hasher.finalize())
}

pub fn project_cache_key(
    source: &str,
    target: &str,
    name: &str,
    files_json: &str,
    display: DisplayMode,
) -> String {
    let mut hasher = Sha256::new();
    hasher.update(
        format!(
            "{ENGINE_VERSION}|{source}|{target}|{name}|{files_json}{}",
            display.cache_suffix()
        )
        .as_bytes(),
    );
    hex::encode(hasher.finalize())
}

pub fn project_request(
    source: SourceLanguage,
    target: TargetLanguage,
    name: &str,
    files_json: &str,
) -> Result<ProjectRequest, String> {
    let entries: Vec<ProjectEntry> = serde_json::from_str(files_json)
        .map_err(|_| "La lista de archivos del proyecto no es válida".to_string())?;
    let mut files = Vec::new();
    let mut ignored = Vec::new();
    for entry in entries {
        match entry.content {
            Some(content) if !entry.ignored => files.push(ProjectFile {
                path: entry.path,
                content,
            }),
            _ => ignored.push(entry.path),
        }
    }
    Ok(ProjectRequest {
        source,
        target,
        name: name.to_string(),
        files,
        ignored,
    })
}

struct InFlight;

impl InFlight {
    fn start() -> Self {
        METRICS.jobs_in_flight.inc();
        Self
    }
}

impl Drop for InFlight {
    fn drop(&mut self) {
        METRICS.jobs_in_flight.dec();
    }
}

fn error_phase(error: &EngineError) -> Option<&'static str> {
    match error {
        EngineError::Empty | EngineError::TooLarge(_) | EngineError::TooManyLines(_) => {
            Some(Phase::Lex.as_str())
        }
        EngineError::Syntax { .. } | EngineError::TooDeep { .. } => Some(Phase::Parse.as_str()),
        EngineError::NotRecognized(_) | EngineError::Limit(_) => Some(Phase::Transform.as_str()),
        EngineError::Timeout => None,
    }
}

struct Header<'a> {
    id: &'a str,
    status: JobStatus,
    source: &'a str,
    target: &'a str,
}

struct Notice<'a> {
    severity: Severity,
    code: &'a str,
    text: String,
}

type Work<T> = Box<dyn FnOnce(Instant) -> Result<T, EngineError> + Send>;

struct Prepared<T> {
    lines_in: u64,
    announce: String,
    timeout: Duration,
    work: Work<T>,
}

trait Kind {
    type Job: Send + Sync;
    type Metrics: Default + Clone + Serialize + Send + Sync;
    type Output: Clone + Serialize + Send + Sync;
    type Cached: Serialize + DeserializeOwned + Send + Sync;
    type Translation: Send + 'static;
    const TABLE: Table;
    const SPAN: &'static str;
    const CACHE: &'static str;
    const MISSING: &'static str;
    const FINISHED: &'static str;
    const LEASED: &'static str;
    const CACHE_READ: &'static str;
    const CACHE_WRITE: &'static str;
    const CRASH: &'static str;
    const FAILED: &'static str;
    const DONE: &'static str;

    fn header(job: &Self::Job) -> Header<'_>;
    fn load(store: &Store, id: &str) -> impl Future<Output = Result<Option<Self::Job>>> + Send;
    fn finish(
        store: &Store,
        finish: Finish<'_, Self::Metrics, Self::Output>,
    ) -> impl Future<Output = Result<bool>> + Send;
    fn cache_key(job: &Self::Job, source: SourceLanguage, target: TargetLanguage) -> String;
    fn prepare(
        job: &Self::Job,
        source: SourceLanguage,
        target: TargetLanguage,
        config: &Config,
    ) -> Result<Prepared<Self::Translation>, String>;
    fn split(translation: Self::Translation) -> (Self::Output, Self::Metrics, Vec<PhaseRecord>);
    fn unpack(cached: &Self::Cached) -> (&Self::Output, &Self::Metrics);
    fn pack(output: Self::Output, metrics: Self::Metrics) -> Self::Cached;
    fn summary(output: &Self::Output) -> &str;
    fn rules(output: &Self::Output) -> &[RuleUsage];
    fn notices(output: &Self::Output) -> Vec<Notice<'_>>;
    fn failure(lines_in: u64, total_ms: u64) -> Self::Metrics;
    fn total_ms(metrics: &mut Self::Metrics) -> &mut u64;
    fn tally(metrics: &Self::Metrics) -> (u64, u64, f64);
}

struct FileKind;

impl Kind for FileKind {
    type Job = Job;
    type Metrics = JobMetrics;
    type Output = JobResult;
    type Cached = CachedResult;
    type Translation = Translation;
    const TABLE: Table = Table::Job;
    const SPAN: &'static str = "migrador.job";
    const CACHE: &'static str = "result";
    const MISSING: &'static str = "el job no existe en la base; se descarta el mensaje";
    const FINISHED: &'static str = "job ya terminado; se descarta el mensaje";
    const LEASED: &'static str =
        "otro worker tiene el lease vigente o el job ya terminó; se descarta el mensaje";
    const CACHE_READ: &'static str = "no se pudo consultar la caché de resultados";
    const CACHE_WRITE: &'static str = "no se pudo guardar el resultado en caché";
    const CRASH: &'static str = "el motor no pudo procesar la entrada";
    const FAILED: &'static str = "traducción fallida";
    const DONE: &'static str = "traducción terminada";

    fn header(job: &Job) -> Header<'_> {
        Header {
            id: &job.id,
            status: job.status,
            source: &job.source_language,
            target: &job.target_language,
        }
    }

    fn load(store: &Store, id: &str) -> impl Future<Output = Result<Option<Job>>> + Send {
        store.load_job(id)
    }

    fn finish(store: &Store, finish: Finish<'_>) -> impl Future<Output = Result<bool>> + Send {
        store.finish(finish)
    }

    fn cache_key(job: &Job, source: SourceLanguage, target: TargetLanguage) -> String {
        format!(
            "{RESULT_PREFIX}{}",
            cache_key(
                source.as_str(),
                target.as_str(),
                &job.source_code,
                job.display
            )
        )
    }

    fn prepare(
        job: &Job,
        source: SourceLanguage,
        target: TargetLanguage,
        config: &Config,
    ) -> Result<Prepared<Translation>, String> {
        let lines_in = job.source_code.lines().count() as u64;
        let code = job.source_code.clone();
        let file_name = job.file_name.clone();
        let display = job.display;
        Ok(Prepared {
            lines_in,
            announce: format!(
                "Traducción {} a {} iniciada ({} líneas)",
                source.as_str(),
                target.as_str(),
                lines_in
            ),
            timeout: config.job_timeout,
            work: Box::new(move |deadline| {
                engine::translate_isolated(
                    Request {
                        source,
                        target,
                        code: &code,
                        file_name: file_name.as_deref(),
                    },
                    Options {
                        fragment: false,
                        deadline: Some(deadline),
                        display,
                    },
                )
            }),
        })
    }

    fn split(translation: Translation) -> (JobResult, JobMetrics, Vec<PhaseRecord>) {
        (translation.result, translation.metrics, translation.phases)
    }

    fn unpack(cached: &CachedResult) -> (&JobResult, &JobMetrics) {
        (&cached.result, &cached.metrics)
    }

    fn pack(result: JobResult, metrics: JobMetrics) -> CachedResult {
        CachedResult { result, metrics }
    }

    fn summary(output: &JobResult) -> &str {
        &output.report.summary
    }

    fn rules(output: &JobResult) -> &[RuleUsage] {
        &output.report.rules_applied
    }

    fn notices(output: &JobResult) -> Vec<Notice<'_>> {
        output
            .report
            .warnings
            .iter()
            .map(|warning| Notice {
                severity: warning.severity,
                code: &warning.code,
                text: format!(
                    "Línea {}: {} {}",
                    warning.line, warning.code, warning.message
                ),
            })
            .collect()
    }

    fn failure(lines_in: u64, total_ms: u64) -> JobMetrics {
        JobMetrics {
            lines_in,
            total_ms,
            ..JobMetrics::default()
        }
    }

    fn total_ms(metrics: &mut JobMetrics) -> &mut u64 {
        &mut metrics.total_ms
    }

    fn tally(metrics: &JobMetrics) -> (u64, u64, f64) {
        (metrics.lines_in, metrics.lines_out, metrics.coverage)
    }
}

struct ProjectKind;

impl Kind for ProjectKind {
    type Job = ProjectJob;
    type Metrics = ProjectMetrics;
    type Output = ProjectResult;
    type Cached = CachedProject;
    type Translation = ProjectTranslation;
    const TABLE: Table = Table::Project;
    const SPAN: &'static str = "migrador.project";
    const CACHE: &'static str = "project";
    const MISSING: &'static str = "el proyecto no existe en la base; se descarta el mensaje";
    const FINISHED: &'static str = "proyecto ya terminado; se descarta el mensaje";
    const LEASED: &'static str =
        "otro worker tiene el lease vigente o el proyecto ya terminó; se descarta el mensaje";
    const CACHE_READ: &'static str = "no se pudo consultar la caché de proyectos";
    const CACHE_WRITE: &'static str = "no se pudo guardar el proyecto en caché";
    const CRASH: &'static str = "el motor no pudo procesar el proyecto";
    const FAILED: &'static str = "proyecto fallido";
    const DONE: &'static str = "proyecto terminado";

    fn header(job: &ProjectJob) -> Header<'_> {
        Header {
            id: &job.id,
            status: job.status,
            source: &job.source_language,
            target: &job.target_language,
        }
    }

    fn load(store: &Store, id: &str) -> impl Future<Output = Result<Option<ProjectJob>>> + Send {
        store.load_project(id)
    }

    fn finish(
        store: &Store,
        finish: ProjectFinish<'_>,
    ) -> impl Future<Output = Result<bool>> + Send {
        store.finish_project(finish)
    }

    fn cache_key(job: &ProjectJob, source: SourceLanguage, target: TargetLanguage) -> String {
        format!(
            "{PROJECT_RESULT_PREFIX}{}",
            project_cache_key(
                source.as_str(),
                target.as_str(),
                &job.project_name,
                &job.files_json,
                job.display
            )
        )
    }

    fn prepare(
        job: &ProjectJob,
        source: SourceLanguage,
        target: TargetLanguage,
        _config: &Config,
    ) -> Result<Prepared<ProjectTranslation>, String> {
        let request = project_request(source, target, &job.project_name, &job.files_json)?;
        let job_display = job.display;
        let lines_in: u64 = request
            .files
            .iter()
            .map(|file| file.content.lines().count() as u64)
            .sum();
        Ok(Prepared {
            lines_in,
            announce: format!(
                "Proyecto {} a {} iniciado ({} archivos, {} ignorados, {} líneas)",
                source.as_str(),
                target.as_str(),
                request.files.len(),
                request.ignored.len(),
                lines_in
            ),
            timeout: project::TIMEOUT,
            work: Box::new(move |deadline| {
                project::translate_project_isolated(
                    request,
                    Some(deadline),
                    project::ProjectOptions {
                        display: job_display,
                    },
                )
            }),
        })
    }

    fn split(translation: ProjectTranslation) -> (ProjectResult, ProjectMetrics, Vec<PhaseRecord>) {
        (translation.result, translation.metrics, translation.phases)
    }

    fn unpack(cached: &CachedProject) -> (&ProjectResult, &ProjectMetrics) {
        (&cached.result, &cached.metrics)
    }

    fn pack(result: ProjectResult, metrics: ProjectMetrics) -> CachedProject {
        CachedProject { result, metrics }
    }

    fn summary(output: &ProjectResult) -> &str {
        &output.report.summary
    }

    fn rules(output: &ProjectResult) -> &[RuleUsage] {
        &output.report.rules_applied
    }

    fn notices(output: &ProjectResult) -> Vec<Notice<'_>> {
        output
            .report
            .warnings
            .iter()
            .map(|warning| Notice {
                severity: warning.severity,
                code: &warning.code,
                text: format!(
                    "{}:{}: {} {}",
                    warning.path, warning.line, warning.code, warning.message
                ),
            })
            .collect()
    }

    fn failure(lines_in: u64, total_ms: u64) -> ProjectMetrics {
        ProjectMetrics {
            lines_in,
            total_ms,
            ..ProjectMetrics::default()
        }
    }

    fn total_ms(metrics: &mut ProjectMetrics) -> &mut u64 {
        &mut metrics.total_ms
    }

    fn tally(metrics: &ProjectMetrics) -> (u64, u64, f64) {
        (metrics.lines_in, metrics.lines_out, metrics.coverage)
    }
}

impl Pipeline {
    fn lease_token(&self) -> String {
        let suffix = uuid::Uuid::new_v4().simple().to_string();
        format!("{}:{}", self.config.worker_id, &suffix[..12])
    }

    fn lost_lease(&self, job_id: &str) {
        METRICS
            .jobs_skipped
            .with_label_values(&["lease_lost"])
            .inc();
        tracing::warn!(job = %job_id, "el lease venció y otro worker tomó el job; se descarta este resultado");
    }

    async fn event(
        &self,
        job_id: &str,
        phase: Option<&str>,
        level: &str,
        message: &str,
        duration_ms: Option<u64>,
    ) -> Result<()> {
        self.store
            .append_event(Event {
                job_id,
                ts: None,
                phase,
                level,
                message,
                duration_ms,
            })
            .await
    }

    pub async fn run(&self, job_id: &str, traceparent: Option<&str>) -> Result<RunOutcome> {
        self.run_kind::<FileKind>(job_id, traceparent).await
    }

    pub async fn run_project(&self, job_id: &str, traceparent: Option<&str>) -> Result<RunOutcome> {
        self.run_kind::<ProjectKind>(job_id, traceparent).await
    }

    async fn run_kind<K: Kind>(
        &self,
        job_id: &str,
        traceparent: Option<&str>,
    ) -> Result<RunOutcome> {
        let Some(job) = K::load(&self.store, job_id).await? else {
            tracing::warn!(job = %job_id, "{}", K::MISSING);
            return Ok(RunOutcome::Missing);
        };
        let header = K::header(&job);
        if matches!(header.status, JobStatus::Done | JobStatus::Failed) {
            tracing::info!(job = %job_id, status = header.status.as_str(), "{}", K::FINISHED);
            return Ok(RunOutcome::Finished);
        }
        let started = Instant::now();
        let parent = telemetry::extract_parent(traceparent);
        let cx = telemetry::child(
            &parent,
            K::SPAN.into(),
            vec![
                KeyValue::new("migrador.job.id", header.id.to_string()),
                KeyValue::new("migrador.source", header.source.to_string()),
                KeyValue::new("migrador.target", header.target.to_string()),
            ],
        );
        let trace_id = telemetry::trace_id(&cx);
        let lease = self.lease_token();
        if !self
            .store
            .claim(
                K::TABLE,
                header.id,
                &lease,
                self.config.lease,
                trace_id.as_deref(),
            )
            .await?
        {
            telemetry::end(&cx);
            tracing::info!(job = %job_id, "{}", K::LEASED);
            return Ok(RunOutcome::Leased);
        }
        let _guard = InFlight::start();
        let outcome = self
            .process::<K>(&job, &cx, started, &lease)
            .instrument(telemetry::log_span(&cx))
            .await;
        if let Err(error) = &outcome {
            telemetry::fail(&cx, &error.to_string());
        }
        telemetry::end(&cx);
        if let Err(error) = self.valkey.delete(SUMMARY_KEY).await {
            tracing::warn!(%error, "no se pudo invalidar el resumen del API");
        }
        outcome.map(|()| RunOutcome::Processed)
    }

    async fn lookup<K: Kind>(&self, key: &str) -> Option<K::Cached> {
        match self.valkey.get_string(key).await {
            Ok(Some(text)) => {
                if let Ok(cached) = serde_json::from_str::<K::Cached>(&text) {
                    METRICS
                        .cache_requests
                        .with_label_values(&[K::CACHE, "hit"])
                        .inc();
                    return Some(cached);
                }
                METRICS
                    .cache_requests
                    .with_label_values(&[K::CACHE, "miss"])
                    .inc();
            }
            Ok(None) => METRICS
                .cache_requests
                .with_label_values(&[K::CACHE, "miss"])
                .inc(),
            Err(error) => {
                METRICS
                    .cache_requests
                    .with_label_values(&[K::CACHE, "error"])
                    .inc();
                tracing::warn!(%error, "{}", K::CACHE_READ);
            }
        }
        None
    }

    async fn process<K: Kind>(
        &self,
        job: &K::Job,
        cx: &opentelemetry::Context,
        started: Instant,
        lease: &str,
    ) -> Result<()> {
        let header = K::header(job);
        let source = SourceLanguage::parse(header.source);
        let target = TargetLanguage::parse(header.target);
        let (Some(source), Some(target)) = (source, target) else {
            let message = format!(
                "Combinación de lenguajes no soportada: {} a {}",
                header.source, header.target
            );
            return self
                .fail::<K>(
                    header.id,
                    cx,
                    started,
                    lease,
                    &message,
                    None,
                    K::Metrics::default(),
                )
                .await;
        };
        let key = K::cache_key(job, source, target);
        if let Some(cached) = self.lookup::<K>(&key).await {
            return self
                .cached::<K>(header.id, source, target, &cached, started, lease)
                .await;
        }
        let prepared = match K::prepare(job, source, target, &self.config) {
            Ok(prepared) => prepared,
            Err(message) => {
                return self
                    .fail::<K>(
                        header.id,
                        cx,
                        started,
                        lease,
                        &message,
                        Some(Phase::Lex.as_str()),
                        K::Metrics::default(),
                    )
                    .await;
            }
        };
        self.event(header.id, None, "info", &prepared.announce, None)
            .await?;
        let timeout = prepared.timeout;
        let deadline = Instant::now() + timeout;
        let run = prepared.work;
        let work = tokio::task::spawn_blocking(move || run(deadline));
        let outcome = match tokio::time::timeout(timeout + Duration::from_secs(1), work).await {
            Ok(Ok(result)) => result,
            Ok(Err(_)) => Err(EngineError::syntax(1, 1, K::CRASH)),
            Err(_) => Err(EngineError::Timeout),
        };
        match outcome {
            Ok(translation) => {
                self.done::<K>(
                    header.id,
                    cx,
                    source,
                    target,
                    translation,
                    &key,
                    started,
                    lease,
                )
                .await
            }
            Err(error) => {
                let metrics = K::failure(prepared.lines_in, started.elapsed().as_millis() as u64);
                METRICS
                    .jobs
                    .with_label_values(&["failed", source.as_str(), target.as_str()])
                    .inc();
                self.fail::<K>(
                    header.id,
                    cx,
                    started,
                    lease,
                    &error.to_string(),
                    error_phase(&error),
                    metrics,
                )
                .await
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    async fn fail<K: Kind>(
        &self,
        job_id: &str,
        cx: &opentelemetry::Context,
        started: Instant,
        lease: &str,
        message: &str,
        phase: Option<&str>,
        metrics: K::Metrics,
    ) -> Result<()> {
        telemetry::fail(cx, message);
        self.event(job_id, phase, "error", message, None).await?;
        let kept = K::finish(
            &self.store,
            Finish {
                job_id,
                lease: Some(lease),
                status: JobStatus::Failed,
                metrics: &metrics,
                result: None,
                error: Some(message),
                cache_hit: false,
            },
        )
        .await?;
        if !kept {
            self.lost_lease(job_id);
            return Ok(());
        }
        METRICS
            .job_duration
            .with_label_values(&["failed"])
            .observe(started.elapsed().as_secs_f64());
        tracing::warn!(job = %job_id, error = %message, "{}", K::FAILED);
        Ok(())
    }

    async fn cached<K: Kind>(
        &self,
        job_id: &str,
        source: SourceLanguage,
        target: TargetLanguage,
        cached: &K::Cached,
        started: Instant,
        lease: &str,
    ) -> Result<()> {
        let (output, metrics) = K::unpack(cached);
        self.event(
            job_id,
            Some(Phase::Report.as_str()),
            "info",
            &format!("Resultado tomado de la caché: {}", K::summary(output)),
            Some(0),
        )
        .await?;
        let kept = K::finish(
            &self.store,
            Finish {
                job_id,
                lease: Some(lease),
                status: JobStatus::Done,
                metrics,
                result: Some(output),
                error: None,
                cache_hit: true,
            },
        )
        .await?;
        if !kept {
            self.lost_lease(job_id);
            return Ok(());
        }
        METRICS
            .jobs
            .with_label_values(&["done", source.as_str(), target.as_str()])
            .inc();
        METRICS
            .job_duration
            .with_label_values(&["done"])
            .observe(started.elapsed().as_secs_f64());
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    async fn done<K: Kind>(
        &self,
        job_id: &str,
        cx: &opentelemetry::Context,
        source: SourceLanguage,
        target: TargetLanguage,
        translation: K::Translation,
        key: &str,
        started: Instant,
        lease: &str,
    ) -> Result<()> {
        let (output, mut metrics, phases) = K::split(translation);
        for record in &phases {
            let phase = record.phase.as_str();
            let duration_ms = record.duration.as_millis() as u64;
            self.store
                .append_event(Event {
                    job_id,
                    ts: Some(record.started.into()),
                    phase: Some(phase),
                    level: "info",
                    message: &record.detail,
                    duration_ms: Some(duration_ms),
                })
                .await?;
            telemetry::timed_child(
                cx,
                format!("migrador.{phase}"),
                record.started,
                record.started + record.duration,
                vec![KeyValue::new("migrador.phase", phase)],
            );
            METRICS
                .phase_duration
                .with_label_values(&[phase])
                .observe(record.duration.as_secs_f64());
        }
        let notices = K::notices(&output);
        for notice in notices.iter().take(MAX_WARNING_EVENTS) {
            let level = match notice.severity {
                Severity::Info => "info",
                Severity::Warning => "warn",
                Severity::Error | Severity::Blocking => "error",
            };
            self.event(
                job_id,
                Some(Phase::Report.as_str()),
                level,
                &notice.text,
                None,
            )
            .await?;
        }
        if notices.len() > MAX_WARNING_EVENTS {
            self.event(
                job_id,
                Some(Phase::Report.as_str()),
                "info",
                &format!(
                    "{} warnings más en el reporte",
                    notices.len() - MAX_WARNING_EVENTS
                ),
                None,
            )
            .await?;
        }
        let total_ms = K::total_ms(&mut metrics);
        *total_ms = (*total_ms).max(started.elapsed().as_millis() as u64);
        let kept = K::finish(
            &self.store,
            Finish {
                job_id,
                lease: Some(lease),
                status: JobStatus::Done,
                metrics: &metrics,
                result: Some(&output),
                error: None,
                cache_hit: false,
            },
        )
        .await?;
        if !kept {
            self.lost_lease(job_id);
            return Ok(());
        }
        let cached = K::pack(output.clone(), metrics.clone());
        if let Err(error) = self
            .valkey
            .set_json(key, &cached, Some(self.config.result_cache_ttl_seconds))
            .await
        {
            tracing::warn!(%error, "{}", K::CACHE_WRITE);
        }
        for rule in K::rules(&output) {
            METRICS
                .rules_applied
                .with_label_values(&[rule.id.as_str()])
                .inc_by(rule.count);
        }
        for notice in &notices {
            METRICS.warnings.with_label_values(&[notice.code]).inc();
        }
        let (lines_in, lines_out, coverage) = K::tally(&metrics);
        METRICS
            .lines_processed
            .with_label_values(&["in"])
            .inc_by(lines_in);
        METRICS
            .lines_processed
            .with_label_values(&["out"])
            .inc_by(lines_out);
        METRICS.coverage.observe(coverage);
        METRICS
            .jobs
            .with_label_values(&["done", source.as_str(), target.as_str()])
            .inc();
        METRICS
            .job_duration
            .with_label_values(&["done"])
            .observe(started.elapsed().as_secs_f64());
        cx.span()
            .set_attribute(KeyValue::new("migrador.coverage", coverage));
        tracing::info!(job = %job_id, summary = %K::summary(&output), "{}", K::DONE);
        Ok(())
    }
}

async fn acknowledge(pipeline: &Pipeline, message: &Message, reason: Option<&str>) {
    if let Some(reason) = reason {
        METRICS.jobs_skipped.with_label_values(&[reason]).inc();
    }
    if let Err(error) = pipeline.valkey.ack(message).await {
        tracing::error!(job = %message.job_id, %error, "no se pudo confirmar el mensaje");
    }
}

async fn exhaust<K: Kind>(pipeline: &Pipeline, job_id: &str, reason: &str) -> Result<bool> {
    K::finish(
        &pipeline.store,
        Finish {
            job_id,
            lease: None,
            status: JobStatus::Failed,
            metrics: &K::Metrics::default(),
            result: None,
            error: Some(reason),
            cache_hit: false,
        },
    )
    .await
}

async fn dead_letter(pipeline: &Pipeline, message: &Message) {
    let reason = format!(
        "Se agotaron {} intentos de procesamiento",
        pipeline.config.max_deliveries
    );
    let closed = if message.project {
        exhaust::<ProjectKind>(pipeline, &message.job_id, &reason).await
    } else {
        exhaust::<FileKind>(pipeline, &message.job_id, &reason).await
    };
    match closed {
        Ok(true) => {
            tracing::error!(job = %message.job_id, "demasiados intentos; se envía a la DLQ");
            let _ = pipeline
                .store
                .append_event(Event {
                    job_id: &message.job_id,
                    ts: None,
                    phase: None,
                    level: "error",
                    message: &reason,
                    duration_ms: None,
                })
                .await;
            let _ = pipeline.valkey.delete(SUMMARY_KEY).await;
            let _ = pipeline.valkey.dead_letter(message, "max_deliveries").await;
        }
        Ok(false) => acknowledge(pipeline, message, Some("leased")).await,
        Err(error) => {
            tracing::error!(job = %message.job_id, %error, "no se pudo cerrar el job agotado; se reintentará")
        }
    }
}

pub async fn handle(pipeline: Arc<Pipeline>, message: Message) {
    let table = if message.project {
        Table::Project
    } else {
        Table::Job
    };
    match pipeline.store.status(table, &message.job_id).await {
        Ok(None) => return acknowledge(&pipeline, &message, Some("missing")).await,
        Ok(Some(JobStatus::Done | JobStatus::Failed)) => {
            return acknowledge(&pipeline, &message, Some("finished")).await;
        }
        Ok(Some(_)) => {}
        Err(error) => {
            tracing::error!(job = %message.job_id, %error, "no se pudo leer el estado; se reintentará");
            return;
        }
    }
    let attempts = pipeline.valkey.attempt(&message.job_id).await.unwrap_or(1);
    if attempts > pipeline.config.max_deliveries {
        return dead_letter(&pipeline, &message).await;
    }
    let outcome = if message.project {
        pipeline
            .run_project(&message.job_id, message.traceparent.as_deref())
            .await
    } else {
        pipeline
            .run(&message.job_id, message.traceparent.as_deref())
            .await
    };
    match outcome {
        Ok(outcome) => acknowledge(&pipeline, &message, outcome.skip_reason()).await,
        Err(error) => {
            tracing::error!(job = %message.job_id, %error, "fallo de infraestructura; se reintentará")
        }
    }
}

fn spawn_handle(
    pipeline: Arc<Pipeline>,
    message: Message,
    in_flight: Arc<Mutex<HashSet<String>>>,
    permit: Option<OwnedSemaphorePermit>,
) {
    if !in_flight
        .lock()
        .expect("in_flight")
        .insert(message.stream_id.clone())
    {
        return;
    }
    tokio::spawn(async move {
        let stream_id = message.stream_id.clone();
        handle(pipeline, message).await;
        in_flight.lock().expect("in_flight").remove(&stream_id);
        drop(permit);
    });
}

async fn next_message(
    pipeline: &Pipeline,
    consumer: &str,
    in_flight: &Mutex<HashSet<String>>,
    shutdown: &mut watch::Receiver<bool>,
) -> Option<Message> {
    if let Ok(pending) = pipeline.valkey.own_pending(consumer).await {
        let busy = in_flight.lock().expect("in_flight").clone();
        if let Some(message) = pending
            .into_iter()
            .find(|message| !busy.contains(&message.stream_id))
        {
            return Some(message);
        }
    }
    tokio::select! {
        read = pipeline.valkey.read(consumer, 5000) => match read {
            Ok(message) => message,
            Err(error) => {
                tracing::warn!(%error, "la lectura de la cola falló");
                tokio::time::sleep(Duration::from_secs(2)).await;
                None
            }
        },
        _ = shutdown.changed() => None,
    }
}

pub async fn consume(pipeline: Arc<Pipeline>, mut shutdown: watch::Receiver<bool>) {
    let permits = Arc::new(Semaphore::new(pipeline.config.concurrency));
    let in_flight: Arc<Mutex<HashSet<String>>> = Arc::default();
    let consumer = pipeline.config.worker_id.clone();
    let claim_every = Duration::from_millis(pipeline.config.claim_idle_ms.clamp(1000, 60_000));
    let mut last_claim: Option<Instant> = None;
    loop {
        if *shutdown.borrow() {
            break;
        }
        let Ok(permit) = permits.clone().acquire_owned().await else {
            break;
        };
        if last_claim.is_none_or(|at| at.elapsed() >= claim_every) {
            last_claim = Some(Instant::now());
            match pipeline
                .valkey
                .claim_stale(&consumer, pipeline.config.claim_idle_ms)
                .await
            {
                Ok(claimed) => {
                    for message in claimed {
                        spawn_handle(pipeline.clone(), message, in_flight.clone(), None);
                    }
                }
                Err(error) => tracing::warn!(%error, "XAUTOCLAIM falló"),
            }
        }
        if let Some(message) = next_message(&pipeline, &consumer, &in_flight, &mut shutdown).await {
            spawn_handle(pipeline.clone(), message, in_flight.clone(), Some(permit));
        }
    }
    let _ = permits
        .acquire_many(pipeline.config.concurrency as u32)
        .await;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_key_follows_the_contract() {
        let mut hasher = Sha256::new();
        hasher.update(b"3.3.1|cobol|java|DISPLAY \"A\"");
        let expected = hex::encode(hasher.finalize());
        assert_eq!(
            cache_key("cobol", "java", "DISPLAY \"A\"", DisplayMode::Logger),
            expected
        );
        assert_eq!(ENGINE_VERSION, "3.3.1");
        let mut hasher = Sha256::new();
        hasher.update(b"3.3.1|cobol|java|DISPLAY \"A\"|stdout");
        assert_eq!(
            cache_key("cobol", "java", "DISPLAY \"A\"", DisplayMode::Stdout),
            hex::encode(hasher.finalize())
        );
    }

    #[test]
    fn display_mode_column_defaults_to_logger() {
        assert_eq!(DisplayMode::from_column(None), DisplayMode::Logger);
        assert_eq!(DisplayMode::from_column(Some("")), DisplayMode::Logger);
        assert_eq!(DisplayMode::from_column(Some("otro")), DisplayMode::Logger);
        assert_eq!(
            DisplayMode::from_column(Some("stdout")),
            DisplayMode::Stdout
        );
        assert_eq!(
            DisplayMode::from_column(Some("logger")),
            DisplayMode::Logger
        );
    }

    #[test]
    fn project_cache_key_hashes_the_raw_files_json() {
        let files = r#"[{"path":"A.cbl","content":"X"},{"path":"notas.txt","ignored":true}]"#;
        let mut hasher = Sha256::new();
        hasher.update(format!("{ENGINE_VERSION}|cobol|java|demo|{files}").as_bytes());
        assert_eq!(
            project_cache_key("cobol", "java", "demo", files, DisplayMode::Logger),
            hex::encode(hasher.finalize())
        );
        let mut hasher = Sha256::new();
        hasher.update(format!("{ENGINE_VERSION}|cobol|java|demo|{files}|stdout").as_bytes());
        assert_eq!(
            project_cache_key("cobol", "java", "demo", files, DisplayMode::Stdout),
            hex::encode(hasher.finalize())
        );
        let request = project_request(SourceLanguage::Cobol, TargetLanguage::Java, "demo", files)
            .expect("files_json");
        assert_eq!(request.files.len(), 1);
        assert_eq!(request.ignored, vec!["notas.txt".to_string()]);
        assert!(project_request(SourceLanguage::Cobol, TargetLanguage::Java, "demo", "{").is_err());
    }

    const WARNED: &str = include_str!("../tests/fixtures/case-cobol-occurs-unknown/input.cbl");

    fn config() -> Config {
        Config::from_env()
    }

    fn file_job(source: &str, target: &str) -> Job {
        Job {
            id: "job-1".into(),
            status: JobStatus::Queued,
            source_language: source.into(),
            target_language: target.into(),
            file_name: Some("input.cbl".into()),
            source_code: WARNED.into(),
            display: DisplayMode::Logger,
        }
    }

    fn project_job(files_json: String) -> ProjectJob {
        ProjectJob {
            id: "job-2".into(),
            status: JobStatus::Running,
            source_language: "cobol".into(),
            target_language: "python".into(),
            project_name: "demo".into(),
            files_json,
            display: DisplayMode::Logger,
        }
    }

    fn run_work<T>(prepared: Prepared<T>) -> T {
        let deadline = Instant::now() + prepared.timeout;
        (prepared.work)(deadline).expect("traducción")
    }

    #[test]
    fn file_kind_uses_the_display_mode_of_the_job() {
        let config = config();
        let mut job = file_job("cobol", "python");
        let logger = FileKind::split(run_work(
            FileKind::prepare(&job, SourceLanguage::Cobol, TargetLanguage::Python, &config)
                .expect("prepare"),
        ))
        .0
        .code;
        job.display = DisplayMode::Stdout;
        assert_ne!(
            FileKind::cache_key(&job, SourceLanguage::Cobol, TargetLanguage::Python),
            format!(
                "{RESULT_PREFIX}{}",
                cache_key("cobol", "python", WARNED, DisplayMode::Logger)
            )
        );
        let stdout = FileKind::split(run_work(
            FileKind::prepare(&job, SourceLanguage::Cobol, TargetLanguage::Python, &config)
                .expect("prepare"),
        ))
        .0
        .code;
        assert!(logger.contains("logging"));
        assert!(stdout.contains("print("));
        assert_ne!(logger, stdout);
    }

    #[test]
    fn file_kind_translates_and_reports_like_before() {
        let job = file_job("cobol", "java");
        let header = FileKind::header(&job);
        assert_eq!(
            (header.id, header.status, header.source, header.target),
            ("job-1", JobStatus::Queued, "cobol", "java")
        );
        assert_eq!(
            FileKind::cache_key(&job, SourceLanguage::Cobol, TargetLanguage::Java),
            format!(
                "{RESULT_PREFIX}{}",
                cache_key("cobol", "java", WARNED, DisplayMode::Logger)
            )
        );
        let config = config();
        let prepared =
            FileKind::prepare(&job, SourceLanguage::Cobol, TargetLanguage::Java, &config)
                .expect("prepare");
        assert_eq!(prepared.lines_in, WARNED.lines().count() as u64);
        assert_eq!(
            prepared.announce,
            format!(
                "Traducción cobol a java iniciada ({} líneas)",
                WARNED.lines().count()
            )
        );
        assert_eq!(prepared.timeout, config.job_timeout);
        let (output, mut metrics, phases) = FileKind::split(run_work(prepared));
        assert!(!phases.is_empty());
        let notices = FileKind::notices(&output);
        assert!(!notices.is_empty());
        let first = &output.report.warnings[0];
        assert_eq!(notices[0].code, first.code);
        assert_eq!(notices[0].severity, first.severity);
        assert_eq!(
            notices[0].text,
            format!("Línea {}: {} {}", first.line, first.code, first.message)
        );
        assert_eq!(FileKind::summary(&output), output.report.summary);
        assert_eq!(
            FileKind::rules(&output),
            output.report.rules_applied.as_slice()
        );
        *FileKind::total_ms(&mut metrics) = 7;
        assert_eq!(metrics.total_ms, 7);
        assert_eq!(
            FileKind::tally(&metrics),
            (metrics.lines_in, metrics.lines_out, metrics.coverage)
        );
        let cached = FileKind::pack(output.clone(), metrics.clone());
        let (result, stored) = FileKind::unpack(&cached);
        assert_eq!(result.code, output.code);
        assert_eq!(stored.total_ms, 7);
        let failed = FileKind::failure(3, 9);
        assert_eq!(
            (failed.lines_in, failed.total_ms, failed.lines_out),
            (3, 9, 0)
        );
    }

    #[test]
    fn project_kind_translates_and_reports_like_before() {
        let files = serde_json::json!([
            {"path": "A.cbl", "content": WARNED},
            {"path": "notas.txt", "ignored": true}
        ])
        .to_string();
        let job = project_job(files.clone());
        let header = ProjectKind::header(&job);
        assert_eq!(
            (header.id, header.status, header.source, header.target),
            ("job-2", JobStatus::Running, "cobol", "python")
        );
        assert_eq!(
            ProjectKind::cache_key(&job, SourceLanguage::Cobol, TargetLanguage::Python),
            format!(
                "{PROJECT_RESULT_PREFIX}{}",
                project_cache_key("cobol", "python", "demo", &files, DisplayMode::Logger)
            )
        );
        let prepared = ProjectKind::prepare(
            &job,
            SourceLanguage::Cobol,
            TargetLanguage::Python,
            &config(),
        )
        .expect("prepare");
        assert_eq!(prepared.lines_in, WARNED.lines().count() as u64);
        assert_eq!(
            prepared.announce,
            format!(
                "Proyecto cobol a python iniciado (1 archivos, 1 ignorados, {} líneas)",
                WARNED.lines().count()
            )
        );
        assert_eq!(prepared.timeout, project::TIMEOUT);
        let (output, mut metrics, phases) = ProjectKind::split(run_work(prepared));
        assert!(!phases.is_empty());
        let notices = ProjectKind::notices(&output);
        assert!(!notices.is_empty());
        let first = &output.report.warnings[0];
        assert_eq!(notices[0].code, first.code);
        assert_eq!(
            notices[0].text,
            format!(
                "{}:{}: {} {}",
                first.path, first.line, first.code, first.message
            )
        );
        assert_eq!(ProjectKind::summary(&output), output.report.summary);
        assert_eq!(
            ProjectKind::rules(&output),
            output.report.rules_applied.as_slice()
        );
        *ProjectKind::total_ms(&mut metrics) = 11;
        assert_eq!(
            ProjectKind::tally(&metrics),
            (metrics.lines_in, metrics.lines_out, metrics.coverage)
        );
        let cached = ProjectKind::pack(output.clone(), metrics.clone());
        let (result, stored) = ProjectKind::unpack(&cached);
        assert_eq!(result.entrypoint, output.entrypoint);
        assert_eq!(stored.total_ms, 11);
        let failed = ProjectKind::failure(4, 12);
        assert_eq!((failed.lines_in, failed.total_ms, failed.files), (4, 12, 0));
        let broken = project_job("{".into());
        assert!(
            ProjectKind::prepare(
                &broken,
                SourceLanguage::Cobol,
                TargetLanguage::Python,
                &config()
            )
            .is_err()
        );
    }

    #[test]
    fn kinds_keep_their_names_and_messages() {
        assert!(matches!(FileKind::TABLE, Table::Job));
        assert!(matches!(ProjectKind::TABLE, Table::Project));
        assert_eq!(
            (FileKind::SPAN, FileKind::CACHE),
            ("migrador.job", "result")
        );
        assert_eq!(
            (ProjectKind::SPAN, ProjectKind::CACHE),
            ("migrador.project", "project")
        );
        assert_eq!(FileKind::DONE, "traducción terminada");
        assert_eq!(ProjectKind::FAILED, "proyecto fallido");
    }
}
