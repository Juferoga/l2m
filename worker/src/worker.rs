use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::Result;
use opentelemetry::KeyValue;
use opentelemetry::trace::TraceContextExt;
use sha2::{Digest, Sha256};
use tokio::sync::{OwnedSemaphorePermit, Semaphore, watch};
use tracing::Instrument;

use crate::config::Config;
use crate::engine::project::{self, ProjectRequest, ProjectTranslation};
use crate::engine::{self, EngineError, Options, Phase, Request, Translation};
use crate::model::{
    CachedProject, CachedResult, ENGINE_VERSION, JobMetrics, JobStatus, ProjectEntry, ProjectFile,
    ProjectJob, ProjectMetrics, Severity, SourceLanguage, TargetLanguage,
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

pub fn cache_key(source: &str, target: &str, code: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(format!("{ENGINE_VERSION}|{source}|{target}|{code}").as_bytes());
    hex::encode(hasher.finalize())
}

pub fn project_cache_key(source: &str, target: &str, name: &str, files_json: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(format!("{ENGINE_VERSION}|{source}|{target}|{name}|{files_json}").as_bytes());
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
        let Some(job) = self.store.load_job(job_id).await? else {
            tracing::warn!(job = %job_id, "el job no existe en la base; se descarta el mensaje");
            return Ok(RunOutcome::Missing);
        };
        if matches!(job.status, JobStatus::Done | JobStatus::Failed) {
            tracing::info!(job = %job_id, status = job.status.as_str(), "job ya terminado; se descarta el mensaje");
            return Ok(RunOutcome::Finished);
        }
        let started = Instant::now();
        let parent = telemetry::extract_parent(traceparent);
        let cx = telemetry::child(
            &parent,
            "migrador.job".into(),
            vec![
                KeyValue::new("migrador.job.id", job.id.clone()),
                KeyValue::new("migrador.source", job.source_language.clone()),
                KeyValue::new("migrador.target", job.target_language.clone()),
            ],
        );
        let trace_id = telemetry::trace_id(&cx);
        let lease = self.lease_token();
        if !self
            .store
            .claim(
                Table::Job,
                &job.id,
                &lease,
                self.config.lease,
                trace_id.as_deref(),
            )
            .await?
        {
            telemetry::end(&cx);
            tracing::info!(job = %job_id, "otro worker tiene el lease vigente o el job ya terminó; se descarta el mensaje");
            return Ok(RunOutcome::Leased);
        }
        let _guard = InFlight::start();
        let outcome = self
            .process(&job, &cx, started, &lease)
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

    async fn process(
        &self,
        job: &crate::model::Job,
        cx: &opentelemetry::Context,
        started: Instant,
        lease: &str,
    ) -> Result<()> {
        let source = SourceLanguage::parse(&job.source_language);
        let target = TargetLanguage::parse(&job.target_language);
        let (Some(source), Some(target)) = (source, target) else {
            let message = format!(
                "Combinación de lenguajes no soportada: {} a {}",
                job.source_language, job.target_language
            );
            return self
                .fail(
                    job,
                    cx,
                    started,
                    lease,
                    &message,
                    None,
                    JobMetrics::default(),
                )
                .await;
        };
        let key = format!(
            "{RESULT_PREFIX}{}",
            cache_key(source.as_str(), target.as_str(), &job.source_code)
        );
        match self.valkey.get_string(&key).await {
            Ok(Some(text)) => {
                if let Ok(cached) = serde_json::from_str::<CachedResult>(&text) {
                    METRICS
                        .cache_requests
                        .with_label_values(&["result", "hit"])
                        .inc();
                    return self
                        .cached(job, source, target, cached, started, lease)
                        .await;
                }
                METRICS
                    .cache_requests
                    .with_label_values(&["result", "miss"])
                    .inc();
            }
            Ok(None) => METRICS
                .cache_requests
                .with_label_values(&["result", "miss"])
                .inc(),
            Err(error) => {
                METRICS
                    .cache_requests
                    .with_label_values(&["result", "error"])
                    .inc();
                tracing::warn!(%error, "no se pudo consultar la caché de resultados");
            }
        }
        self.event(
            &job.id,
            None,
            "info",
            &format!(
                "Traducción {} a {} iniciada ({} líneas)",
                source.as_str(),
                target.as_str(),
                job.source_code.lines().count()
            ),
            None,
        )
        .await?;
        let timeout = self.config.job_timeout;
        let code = job.source_code.clone();
        let file_name = job.file_name.clone();
        let deadline = Instant::now() + timeout;
        let work = tokio::task::spawn_blocking(move || {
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
                },
            )
        });
        let outcome = match tokio::time::timeout(timeout + Duration::from_secs(1), work).await {
            Ok(Ok(result)) => result,
            Ok(Err(_)) => Err(EngineError::syntax(
                1,
                1,
                "el motor no pudo procesar la entrada",
            )),
            Err(_) => Err(EngineError::Timeout),
        };
        match outcome {
            Ok(translation) => {
                self.done(job, cx, source, target, translation, &key, started, lease)
                    .await
            }
            Err(error) => {
                let metrics = JobMetrics {
                    lines_in: job.source_code.lines().count() as u64,
                    total_ms: started.elapsed().as_millis() as u64,
                    ..JobMetrics::default()
                };
                let message = error.to_string();
                let phase = error_phase(&error);
                METRICS
                    .jobs
                    .with_label_values(&["failed", source.as_str(), target.as_str()])
                    .inc();
                self.fail(job, cx, started, lease, &message, phase, metrics)
                    .await
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    async fn fail(
        &self,
        job: &crate::model::Job,
        cx: &opentelemetry::Context,
        started: Instant,
        lease: &str,
        message: &str,
        phase: Option<&str>,
        metrics: JobMetrics,
    ) -> Result<()> {
        telemetry::fail(cx, message);
        self.event(&job.id, phase, "error", message, None).await?;
        let kept = self
            .store
            .finish(Finish {
                job_id: &job.id,
                lease: Some(lease),
                status: JobStatus::Failed,
                metrics: &metrics,
                result: None,
                error: Some(message),
                cache_hit: false,
            })
            .await?;
        if !kept {
            self.lost_lease(&job.id);
            return Ok(());
        }
        METRICS
            .job_duration
            .with_label_values(&["failed"])
            .observe(started.elapsed().as_secs_f64());
        tracing::warn!(job = %job.id, error = %message, "traducción fallida");
        Ok(())
    }

    async fn cached(
        &self,
        job: &crate::model::Job,
        source: SourceLanguage,
        target: TargetLanguage,
        cached: CachedResult,
        started: Instant,
        lease: &str,
    ) -> Result<()> {
        self.event(
            &job.id,
            Some(Phase::Report.as_str()),
            "info",
            &format!(
                "Resultado tomado de la caché: {}",
                cached.result.report.summary
            ),
            Some(0),
        )
        .await?;
        let kept = self
            .store
            .finish(Finish {
                job_id: &job.id,
                lease: Some(lease),
                status: JobStatus::Done,
                metrics: &cached.metrics,
                result: Some(&cached.result),
                error: None,
                cache_hit: true,
            })
            .await?;
        if !kept {
            self.lost_lease(&job.id);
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
    async fn done(
        &self,
        job: &crate::model::Job,
        cx: &opentelemetry::Context,
        source: SourceLanguage,
        target: TargetLanguage,
        translation: Translation,
        key: &str,
        started: Instant,
        lease: &str,
    ) -> Result<()> {
        for record in &translation.phases {
            let phase = record.phase.as_str();
            let duration_ms = record.duration.as_millis() as u64;
            self.store
                .append_event(Event {
                    job_id: &job.id,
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
        let report = &translation.result.report;
        for warning in report.warnings.iter().take(MAX_WARNING_EVENTS) {
            let level = match warning.severity {
                Severity::Info => "info",
                Severity::Warning => "warn",
                Severity::Error => "error",
            };
            self.event(
                &job.id,
                Some(Phase::Report.as_str()),
                level,
                &format!(
                    "Línea {}: {} {}",
                    warning.line, warning.code, warning.message
                ),
                None,
            )
            .await?;
        }
        if report.warnings.len() > MAX_WARNING_EVENTS {
            self.event(
                &job.id,
                Some(Phase::Report.as_str()),
                "info",
                &format!(
                    "{} warnings más en el reporte",
                    report.warnings.len() - MAX_WARNING_EVENTS
                ),
                None,
            )
            .await?;
        }
        let mut metrics = translation.metrics.clone();
        metrics.total_ms = metrics.total_ms.max(started.elapsed().as_millis() as u64);
        let kept = self
            .store
            .finish(Finish {
                job_id: &job.id,
                lease: Some(lease),
                status: JobStatus::Done,
                metrics: &metrics,
                result: Some(&translation.result),
                error: None,
                cache_hit: false,
            })
            .await?;
        if !kept {
            self.lost_lease(&job.id);
            return Ok(());
        }
        let cached = CachedResult {
            result: translation.result.clone(),
            metrics: metrics.clone(),
        };
        if let Err(error) = self
            .valkey
            .set_json(key, &cached, Some(self.config.result_cache_ttl_seconds))
            .await
        {
            tracing::warn!(%error, "no se pudo guardar el resultado en caché");
        }
        for rule in &report.rules_applied {
            METRICS
                .rules_applied
                .with_label_values(&[rule.id.as_str()])
                .inc_by(rule.count);
        }
        for warning in &report.warnings {
            METRICS
                .warnings
                .with_label_values(&[warning.code.as_str()])
                .inc();
        }
        METRICS
            .lines_processed
            .with_label_values(&["in"])
            .inc_by(metrics.lines_in);
        METRICS
            .lines_processed
            .with_label_values(&["out"])
            .inc_by(metrics.lines_out);
        METRICS.coverage.observe(metrics.coverage);
        METRICS
            .jobs
            .with_label_values(&["done", source.as_str(), target.as_str()])
            .inc();
        METRICS
            .job_duration
            .with_label_values(&["done"])
            .observe(started.elapsed().as_secs_f64());
        cx.span()
            .set_attribute(KeyValue::new("migrador.coverage", metrics.coverage));
        tracing::info!(job = %job.id, summary = %report.summary, "traducción terminada");
        Ok(())
    }
}

impl Pipeline {
    pub async fn run_project(&self, job_id: &str, traceparent: Option<&str>) -> Result<RunOutcome> {
        let Some(job) = self.store.load_project(job_id).await? else {
            tracing::warn!(job = %job_id, "el proyecto no existe en la base; se descarta el mensaje");
            return Ok(RunOutcome::Missing);
        };
        if matches!(job.status, JobStatus::Done | JobStatus::Failed) {
            tracing::info!(job = %job_id, status = job.status.as_str(), "proyecto ya terminado; se descarta el mensaje");
            return Ok(RunOutcome::Finished);
        }
        let started = Instant::now();
        let parent = telemetry::extract_parent(traceparent);
        let cx = telemetry::child(
            &parent,
            "migrador.project".into(),
            vec![
                KeyValue::new("migrador.job.id", job.id.clone()),
                KeyValue::new("migrador.source", job.source_language.clone()),
                KeyValue::new("migrador.target", job.target_language.clone()),
            ],
        );
        let trace_id = telemetry::trace_id(&cx);
        let lease = self.lease_token();
        if !self
            .store
            .claim(
                Table::Project,
                &job.id,
                &lease,
                self.config.lease,
                trace_id.as_deref(),
            )
            .await?
        {
            telemetry::end(&cx);
            tracing::info!(job = %job_id, "otro worker tiene el lease vigente o el proyecto ya terminó; se descarta el mensaje");
            return Ok(RunOutcome::Leased);
        }
        let _guard = InFlight::start();
        let outcome = self
            .process_project(&job, &cx, started, &lease)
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

    async fn process_project(
        &self,
        job: &ProjectJob,
        cx: &opentelemetry::Context,
        started: Instant,
        lease: &str,
    ) -> Result<()> {
        let source = SourceLanguage::parse(&job.source_language);
        let target = TargetLanguage::parse(&job.target_language);
        let (Some(source), Some(target)) = (source, target) else {
            let message = format!(
                "Combinación de lenguajes no soportada: {} a {}",
                job.source_language, job.target_language
            );
            return self
                .fail_project(
                    job,
                    cx,
                    started,
                    lease,
                    &message,
                    None,
                    ProjectMetrics::default(),
                )
                .await;
        };
        let key = format!(
            "{PROJECT_RESULT_PREFIX}{}",
            project_cache_key(
                source.as_str(),
                target.as_str(),
                &job.project_name,
                &job.files_json
            )
        );
        match self.valkey.get_string(&key).await {
            Ok(Some(text)) => match serde_json::from_str::<CachedProject>(&text) {
                Ok(cached) => {
                    METRICS
                        .cache_requests
                        .with_label_values(&["project", "hit"])
                        .inc();
                    return self
                        .cached_project(job, source, target, cached, started, lease)
                        .await;
                }
                Err(_) => METRICS
                    .cache_requests
                    .with_label_values(&["project", "miss"])
                    .inc(),
            },
            Ok(None) => METRICS
                .cache_requests
                .with_label_values(&["project", "miss"])
                .inc(),
            Err(error) => {
                METRICS
                    .cache_requests
                    .with_label_values(&["project", "error"])
                    .inc();
                tracing::warn!(%error, "no se pudo consultar la caché de proyectos");
            }
        }
        let request = match project_request(source, target, &job.project_name, &job.files_json) {
            Ok(request) => request,
            Err(message) => {
                return self
                    .fail_project(
                        job,
                        cx,
                        started,
                        lease,
                        &message,
                        Some(Phase::Lex.as_str()),
                        ProjectMetrics::default(),
                    )
                    .await;
            }
        };
        let lines_in: u64 = request
            .files
            .iter()
            .map(|file| file.content.lines().count() as u64)
            .sum();
        self.event(
            &job.id,
            None,
            "info",
            &format!(
                "Proyecto {} a {} iniciado ({} archivos, {} ignorados, {} líneas)",
                source.as_str(),
                target.as_str(),
                request.files.len(),
                request.ignored.len(),
                lines_in
            ),
            None,
        )
        .await?;
        let deadline = Instant::now() + project::TIMEOUT;
        let work = tokio::task::spawn_blocking(move || {
            project::translate_project_isolated(request, Some(deadline))
        });
        let outcome =
            match tokio::time::timeout(project::TIMEOUT + Duration::from_secs(1), work).await {
                Ok(Ok(result)) => result,
                Ok(Err(_)) => Err(EngineError::syntax(
                    1,
                    1,
                    "el motor no pudo procesar el proyecto",
                )),
                Err(_) => Err(EngineError::Timeout),
            };
        match outcome {
            Ok(translation) => {
                self.done_project(job, cx, source, target, translation, &key, started, lease)
                    .await
            }
            Err(error) => {
                let metrics = ProjectMetrics {
                    lines_in,
                    total_ms: started.elapsed().as_millis() as u64,
                    ..ProjectMetrics::default()
                };
                METRICS
                    .jobs
                    .with_label_values(&["failed", source.as_str(), target.as_str()])
                    .inc();
                self.fail_project(
                    job,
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
    async fn fail_project(
        &self,
        job: &ProjectJob,
        cx: &opentelemetry::Context,
        started: Instant,
        lease: &str,
        message: &str,
        phase: Option<&str>,
        metrics: ProjectMetrics,
    ) -> Result<()> {
        telemetry::fail(cx, message);
        self.event(&job.id, phase, "error", message, None).await?;
        let kept = self
            .store
            .finish_project(ProjectFinish {
                job_id: &job.id,
                lease: Some(lease),
                status: JobStatus::Failed,
                metrics: &metrics,
                result: None,
                error: Some(message),
                cache_hit: false,
            })
            .await?;
        if !kept {
            self.lost_lease(&job.id);
            return Ok(());
        }
        METRICS
            .job_duration
            .with_label_values(&["failed"])
            .observe(started.elapsed().as_secs_f64());
        tracing::warn!(job = %job.id, error = %message, "proyecto fallido");
        Ok(())
    }

    async fn cached_project(
        &self,
        job: &ProjectJob,
        source: SourceLanguage,
        target: TargetLanguage,
        cached: CachedProject,
        started: Instant,
        lease: &str,
    ) -> Result<()> {
        self.event(
            &job.id,
            Some(Phase::Report.as_str()),
            "info",
            &format!(
                "Resultado tomado de la caché: {}",
                cached.result.report.summary
            ),
            Some(0),
        )
        .await?;
        let kept = self
            .store
            .finish_project(ProjectFinish {
                job_id: &job.id,
                lease: Some(lease),
                status: JobStatus::Done,
                metrics: &cached.metrics,
                result: Some(&cached.result),
                error: None,
                cache_hit: true,
            })
            .await?;
        if !kept {
            self.lost_lease(&job.id);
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
    async fn done_project(
        &self,
        job: &ProjectJob,
        cx: &opentelemetry::Context,
        source: SourceLanguage,
        target: TargetLanguage,
        translation: ProjectTranslation,
        key: &str,
        started: Instant,
        lease: &str,
    ) -> Result<()> {
        for record in &translation.phases {
            let phase = record.phase.as_str();
            let duration_ms = record.duration.as_millis() as u64;
            self.store
                .append_event(Event {
                    job_id: &job.id,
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
        let report = &translation.result.report;
        for warning in report.warnings.iter().take(MAX_WARNING_EVENTS) {
            let level = match warning.severity {
                Severity::Info => "info",
                Severity::Warning => "warn",
                Severity::Error => "error",
            };
            self.event(
                &job.id,
                Some(Phase::Report.as_str()),
                level,
                &format!(
                    "{}:{}: {} {}",
                    warning.path, warning.line, warning.code, warning.message
                ),
                None,
            )
            .await?;
        }
        if report.warnings.len() > MAX_WARNING_EVENTS {
            self.event(
                &job.id,
                Some(Phase::Report.as_str()),
                "info",
                &format!(
                    "{} warnings más en el reporte",
                    report.warnings.len() - MAX_WARNING_EVENTS
                ),
                None,
            )
            .await?;
        }
        let mut metrics = translation.metrics.clone();
        metrics.total_ms = metrics.total_ms.max(started.elapsed().as_millis() as u64);
        let kept = self
            .store
            .finish_project(ProjectFinish {
                job_id: &job.id,
                lease: Some(lease),
                status: JobStatus::Done,
                metrics: &metrics,
                result: Some(&translation.result),
                error: None,
                cache_hit: false,
            })
            .await?;
        if !kept {
            self.lost_lease(&job.id);
            return Ok(());
        }
        let cached = CachedProject {
            result: translation.result.clone(),
            metrics: metrics.clone(),
        };
        if let Err(error) = self
            .valkey
            .set_json(key, &cached, Some(self.config.result_cache_ttl_seconds))
            .await
        {
            tracing::warn!(%error, "no se pudo guardar el proyecto en caché");
        }
        for rule in &report.rules_applied {
            METRICS
                .rules_applied
                .with_label_values(&[rule.id.as_str()])
                .inc_by(rule.count);
        }
        for warning in &report.warnings {
            METRICS
                .warnings
                .with_label_values(&[warning.code.as_str()])
                .inc();
        }
        METRICS
            .lines_processed
            .with_label_values(&["in"])
            .inc_by(metrics.lines_in);
        METRICS
            .lines_processed
            .with_label_values(&["out"])
            .inc_by(metrics.lines_out);
        METRICS.coverage.observe(metrics.coverage);
        METRICS
            .jobs
            .with_label_values(&["done", source.as_str(), target.as_str()])
            .inc();
        METRICS
            .job_duration
            .with_label_values(&["done"])
            .observe(started.elapsed().as_secs_f64());
        cx.span()
            .set_attribute(KeyValue::new("migrador.coverage", metrics.coverage));
        tracing::info!(job = %job.id, summary = %report.summary, "proyecto terminado");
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

async fn dead_letter(pipeline: &Pipeline, message: &Message) {
    let reason = format!(
        "Se agotaron {} intentos de procesamiento",
        pipeline.config.max_deliveries
    );
    let closed = if message.project {
        pipeline
            .store
            .finish_project(ProjectFinish {
                job_id: &message.job_id,
                lease: None,
                status: JobStatus::Failed,
                metrics: &ProjectMetrics::default(),
                result: None,
                error: Some(&reason),
                cache_hit: false,
            })
            .await
    } else {
        pipeline
            .store
            .finish(Finish {
                job_id: &message.job_id,
                lease: None,
                status: JobStatus::Failed,
                metrics: &JobMetrics::default(),
                result: None,
                error: Some(&reason),
                cache_hit: false,
            })
            .await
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
        hasher.update(b"3.0.5|cobol|java|DISPLAY \"A\"");
        let expected = hex::encode(hasher.finalize());
        assert_eq!(cache_key("cobol", "java", "DISPLAY \"A\""), expected);
        assert_eq!(ENGINE_VERSION, "3.0.5");
    }

    #[test]
    fn project_cache_key_hashes_the_raw_files_json() {
        let files = r#"[{"path":"A.cbl","content":"X"},{"path":"notas.txt","ignored":true}]"#;
        let mut hasher = Sha256::new();
        hasher.update(format!("{ENGINE_VERSION}|cobol|java|demo|{files}").as_bytes());
        assert_eq!(
            project_cache_key("cobol", "java", "demo", files),
            hex::encode(hasher.finalize())
        );
        let request = project_request(SourceLanguage::Cobol, TargetLanguage::Java, "demo", files)
            .expect("files_json");
        assert_eq!(request.files.len(), 1);
        assert_eq!(request.ignored, vec!["notas.txt".to_string()]);
        assert!(project_request(SourceLanguage::Cobol, TargetLanguage::Java, "demo", "{").is_err());
    }
}
