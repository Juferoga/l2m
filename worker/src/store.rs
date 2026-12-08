use std::time::{Duration, Instant};

use anyhow::{Context as _, Result};
use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::mysql::{MySqlPool, MySqlPoolOptions};

use crate::model::{
    DisplayMode, Job, JobMetrics, JobResult, JobStatus, ProjectJob, ProjectMetrics, ProjectResult,
};
use crate::telemetry::METRICS;

#[derive(Clone)]
pub struct Store {
    pool: MySqlPool,
}

#[derive(sqlx::FromRow)]
struct JobRow {
    id: String,
    status: String,
    source_language: String,
    target_language: String,
    file_name: Option<String>,
    source_code: String,
    display_mode: Option<String>,
}

fn to_json<T: Serialize>(value: &T) -> Result<String> {
    serde_json::to_string(value).context("serializar JSON")
}

pub struct Finish<'a, M = JobMetrics, R = JobResult> {
    pub job_id: &'a str,
    pub lease: Option<&'a str>,
    pub status: JobStatus,
    pub metrics: &'a M,
    pub result: Option<&'a R>,
    pub error: Option<&'a str>,
    pub cache_hit: bool,
}

pub type ProjectFinish<'a> = Finish<'a, ProjectMetrics, ProjectResult>;

#[derive(sqlx::FromRow)]
struct ProjectRow {
    id: String,
    status: String,
    source_language: String,
    target_language: String,
    project_name: String,
    files_json: String,
    display_mode: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Table {
    Job,
    Project,
}

macro_rules! claim_sql {
    ($table:literal) => {
        concat!(
            "UPDATE ",
            $table,
            " SET status = 'running', lease_owner = ?, lease_until = UTC_TIMESTAMP(3) + INTERVAL ? MICROSECOND, runs = runs + 1, started_at = UTC_TIMESTAMP(3), updated_at = UTC_TIMESTAMP(3), trace_id = COALESCE(?, trace_id), error = NULL WHERE id = ? AND (status = 'queued' OR (status = 'running' AND (lease_until IS NULL OR lease_until < UTC_TIMESTAMP(3))))"
        )
    };
}

macro_rules! close_sql {
    ($table:literal, $fence:literal) => {
        concat!(
            "UPDATE ",
            $table,
            " SET status = ?, metrics_json = ?, result_json = ?, error = ?, cache_hit = ?, lease_until = NULL, started_at = COALESCE(started_at, UTC_TIMESTAMP(3)), finished_at = UTC_TIMESTAMP(3), updated_at = UTC_TIMESTAMP(3) WHERE id = ? AND ",
            $fence
        )
    };
}

impl Table {
    fn status_sql(self) -> &'static str {
        match self {
            Table::Job => "SELECT status FROM migration_job WHERE id = ?",
            Table::Project => "SELECT status FROM project_job WHERE id = ?",
        }
    }

    fn claim_sql(self) -> &'static str {
        match self {
            Table::Job => claim_sql!("migration_job"),
            Table::Project => claim_sql!("project_job"),
        }
    }

    fn close_sql(self, owned: bool) -> &'static str {
        match (self, owned) {
            (Table::Job, true) => {
                close_sql!("migration_job", "status = 'running' AND lease_owner = ?")
            }
            (Table::Job, false) => close_sql!(
                "migration_job",
                "status IN ('queued', 'running') AND (lease_until IS NULL OR lease_until < UTC_TIMESTAMP(3))"
            ),
            (Table::Project, true) => {
                close_sql!("project_job", "status = 'running' AND lease_owner = ?")
            }
            (Table::Project, false) => close_sql!(
                "project_job",
                "status IN ('queued', 'running') AND (lease_until IS NULL OR lease_until < UTC_TIMESTAMP(3))"
            ),
        }
    }
}

pub const RESULT_EVENT: &str = "Resultado registrado";

pub struct Event<'a> {
    pub job_id: &'a str,
    pub ts: Option<DateTime<Utc>>,
    pub phase: Option<&'a str>,
    pub level: &'a str,
    pub message: &'a str,
    pub duration_ms: Option<u64>,
}

impl Store {
    pub async fn connect(url: &str, max_connections: u32) -> Result<Self> {
        let pool = MySqlPoolOptions::new()
            .max_connections(max_connections)
            .acquire_timeout(Duration::from_secs(10))
            .connect(url)
            .await
            .context("conectar a MySQL")?;
        Ok(Self { pool })
    }

    pub fn from_pool(pool: MySqlPool) -> Self {
        Self { pool }
    }

    pub fn pool(&self) -> &MySqlPool {
        &self.pool
    }

    pub async fn ping(&self) -> bool {
        sqlx::query("SELECT 1").execute(&self.pool).await.is_ok()
    }

    pub async fn load_job(&self, id: &str) -> Result<Option<Job>> {
        let started = Instant::now();
        let row: Option<JobRow> = sqlx::query_as(
            "SELECT id, status, source_language, target_language, file_name, source_code, display_mode FROM migration_job WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        METRICS.time_db("getJob", started);
        Ok(row.map(|row| Job {
            id: row.id,
            status: JobStatus::parse(&row.status),
            source_language: row.source_language,
            target_language: row.target_language,
            file_name: row.file_name,
            source_code: row.source_code,
            display: DisplayMode::from_column(row.display_mode.as_deref()),
        }))
    }

    pub async fn status(&self, table: Table, id: &str) -> Result<Option<JobStatus>> {
        let started = Instant::now();
        let row: Option<(String,)> = sqlx::query_as(table.status_sql())
            .bind(id)
            .fetch_optional(&self.pool)
            .await?;
        METRICS.time_db("status", started);
        Ok(row.map(|(status,)| JobStatus::parse(&status)))
    }

    pub async fn claim(
        &self,
        table: Table,
        id: &str,
        lease: &str,
        duration: Duration,
        trace_id: Option<&str>,
    ) -> Result<bool> {
        let started = Instant::now();
        let done = sqlx::query(table.claim_sql())
            .bind(lease)
            .bind(duration.as_micros().min(i64::MAX as u128) as i64)
            .bind(trace_id)
            .bind(id)
            .execute(&self.pool)
            .await?;
        METRICS.time_db("claim", started);
        Ok(done.rows_affected() == 1)
    }

    #[allow(clippy::too_many_arguments)]
    async fn close(
        &self,
        table: Table,
        id: &str,
        lease: Option<&str>,
        status: JobStatus,
        metrics: String,
        result: Option<String>,
        error: Option<&str>,
        cache_hit: bool,
    ) -> Result<bool> {
        let mut tx = self.pool.begin().await?;
        let mut query = sqlx::query(table.close_sql(lease.is_some()))
            .bind(status.as_str())
            .bind(metrics)
            .bind(result)
            .bind(error)
            .bind(cache_hit)
            .bind(id);
        if let Some(lease) = lease {
            query = query.bind(lease);
        }
        let changed = query.execute(&mut *tx).await?.rows_affected() == 1;
        if changed {
            sqlx::query(
                "INSERT INTO migration_event (job_id, ts, phase, level, message, duration_ms) VALUES (?, ?, NULL, 'info', ?, NULL)",
            )
            .bind(id)
            .bind(Utc::now().naive_utc())
            .bind(format!("{RESULT_EVENT} ({})", status.as_str()))
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
        Ok(changed)
    }

    pub async fn finish(&self, finish: Finish<'_>) -> Result<bool> {
        let started = Instant::now();
        let result = match finish.result {
            Some(result) => Some(to_json(result)?),
            None => None,
        };
        let changed = self
            .close(
                Table::Job,
                finish.job_id,
                finish.lease,
                finish.status,
                to_json(finish.metrics)?,
                result,
                finish.error,
                finish.cache_hit,
            )
            .await?;
        METRICS.time_db("finishJob", started);
        Ok(changed)
    }

    pub async fn load_project(&self, id: &str) -> Result<Option<ProjectJob>> {
        let started = Instant::now();
        let row: Option<ProjectRow> = sqlx::query_as(
            "SELECT id, status, source_language, target_language, project_name, files_json, display_mode FROM project_job WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        METRICS.time_db("getProject", started);
        Ok(row.map(|row| ProjectJob {
            id: row.id,
            status: JobStatus::parse(&row.status),
            source_language: row.source_language,
            target_language: row.target_language,
            project_name: row.project_name,
            files_json: row.files_json,
            display: DisplayMode::from_column(row.display_mode.as_deref()),
        }))
    }

    pub async fn finish_project(&self, finish: ProjectFinish<'_>) -> Result<bool> {
        let started = Instant::now();
        let result = match finish.result {
            Some(result) => Some(to_json(result)?),
            None => None,
        };
        let changed = self
            .close(
                Table::Project,
                finish.job_id,
                finish.lease,
                finish.status,
                to_json(finish.metrics)?,
                result,
                finish.error,
                finish.cache_hit,
            )
            .await?;
        METRICS.time_db("finishProject", started);
        Ok(changed)
    }

    pub async fn append_event(&self, event: Event<'_>) -> Result<()> {
        let started = Instant::now();
        let message: String = event.message.chars().take(2000).collect();
        let ts = event.ts.unwrap_or_else(Utc::now).naive_utc();
        sqlx::query(
            "INSERT INTO migration_event (job_id, ts, phase, level, message, duration_ms) VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(event.job_id)
        .bind(ts)
        .bind(event.phase)
        .bind(event.level)
        .bind(message)
        .bind(event.duration_ms.map(|value| value.min(i32::MAX as u64) as i32))
        .execute(&self.pool)
        .await?;
        METRICS.time_db("appendEvent", started);
        Ok(())
    }
}
