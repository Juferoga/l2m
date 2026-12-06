use std::env;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct Config {
    pub worker_id: String,
    pub database_url: String,
    pub valkey_url: String,
    pub concurrency: usize,
    pub metrics_port: u16,
    pub otlp_endpoint: Option<String>,
    pub service_name: String,
    pub environment: String,
    pub result_cache_ttl_seconds: u64,
    pub max_deliveries: i64,
    pub claim_idle_ms: u64,
    pub job_timeout: Duration,
    pub lease: Duration,
    pub project_file_concurrency: usize,
}

fn var(name: &str) -> Option<String> {
    env::var(name).ok().filter(|value| !value.trim().is_empty())
}

fn var_or(name: &str, fallback: &str) -> String {
    var(name).unwrap_or_else(|| fallback.to_string())
}

fn parsed<T: std::str::FromStr>(name: &str, fallback: T) -> T {
    var(name)
        .and_then(|value| value.parse().ok())
        .unwrap_or(fallback)
}

impl Config {
    pub fn from_env() -> Self {
        let host = var("HOSTNAME").unwrap_or_else(|| "local".into());
        let suffix = uuid::Uuid::new_v4().simple().to_string();
        Self {
            worker_id: format!("{host}-{}", &suffix[..6]),
            database_url: var_or(
                "DATABASE_URL",
                "mysql://migrador:migrador@localhost:3306/migrador",
            ),
            valkey_url: var_or("VALKEY_URL", "redis://localhost:6379"),
            concurrency: parsed("WORKER_CONCURRENCY", 2usize).max(1),
            metrics_port: parsed("METRICS_PORT", 9091u16),
            otlp_endpoint: var("OTEL_EXPORTER_OTLP_ENDPOINT"),
            service_name: var_or("OTEL_SERVICE_NAME", "migrador-worker"),
            environment: var_or("APP_ENV", "local"),
            result_cache_ttl_seconds: parsed("RESULT_CACHE_TTL_SECONDS", 7 * 24 * 3600u64),
            max_deliveries: parsed("MAX_DELIVERIES", 3i64),
            claim_idle_ms: parsed("CLAIM_IDLE_MS", 60_000u64),
            job_timeout: Duration::from_millis(parsed("JOB_TIMEOUT_MS", 5_000u64).max(100)),
            lease: Duration::ZERO,
            project_file_concurrency: file_concurrency_from_env(),
        }
        .with_lease(parsed("LEASE_MS", 45_000u64))
    }

    pub fn with_lease(mut self, requested_ms: u64) -> Self {
        self.lease = Duration::from_millis(lease_ms(requested_ms, self.claim_idle_ms));
        self
    }
}

pub fn lease_ms(requested_ms: u64, claim_idle_ms: u64) -> u64 {
    let ceiling = claim_idle_ms.saturating_mul(3) / 4;
    requested_ms.min(ceiling).max(1_000)
}

pub fn file_concurrency_from_env() -> usize {
    parsed(
        "PROJECT_FILE_CONCURRENCY",
        crate::engine::project::DEFAULT_FILE_CONCURRENCY,
    )
    .clamp(1, crate::engine::project::MAX_FILE_CONCURRENCY)
}

#[cfg(test)]
mod tests {
    use super::lease_ms;

    #[test]
    fn lease_stays_below_the_claim_idle_time() {
        assert_eq!(lease_ms(45_000, 60_000), 45_000);
        assert_eq!(lease_ms(90_000, 60_000), 45_000);
        assert_eq!(lease_ms(8_000, 10_000), 7_500);
        assert_eq!(lease_ms(10, 60_000), 1_000);
    }
}
