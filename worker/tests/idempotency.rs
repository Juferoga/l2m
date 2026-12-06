use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use migrador_worker::config::Config;
use migrador_worker::model::JobStatus;
use migrador_worker::store::{Finish, Store, Table};
use migrador_worker::valkey::{Message, Valkey};
use migrador_worker::worker::{Pipeline, RunOutcome, handle};
use sqlx::mysql::MySqlPoolOptions;
use sqlx::{AssertSqlSafe, MySqlPool};

struct Harness {
    admin: MySqlPool,
    database: String,
    pipeline: Arc<Pipeline>,
}

impl Harness {
    async fn start() -> Option<Self> {
        let admin_url = std::env::var("TEST_MYSQL_ADMIN_URL").ok()?;
        let valkey_url = std::env::var("TEST_VALKEY_URL").ok()?;
        let admin = MySqlPoolOptions::new()
            .max_connections(2)
            .connect(&admin_url)
            .await
            .expect("conectar como administrador");
        let database = format!(
            "l2m_test_{}",
            &uuid::Uuid::new_v4().simple().to_string()[..10]
        );
        sqlx::query(AssertSqlSafe(format!("CREATE DATABASE {database}")))
            .execute(&admin)
            .await
            .expect("crear base");
        let url = format!("{}/{database}", admin_url.trim_end_matches('/'));
        let pool = MySqlPoolOptions::new()
            .max_connections(8)
            .connect(&url)
            .await
            .expect("conectar a la base de prueba");
        migrate(&pool).await;
        let mut config = Config::from_env();
        config.claim_idle_ms = 60_000;
        let config = config.with_lease(30_000);
        let pipeline = Arc::new(Pipeline {
            config: Arc::new(config),
            store: Store::from_pool(pool),
            valkey: Valkey::connect(&valkey_url).await.expect("valkey"),
        });
        pipeline.valkey.ensure_group().await.expect("grupo");
        Some(Self {
            admin,
            database,
            pipeline,
        })
    }

    fn pool(&self) -> &MySqlPool {
        self.pipeline.store.pool()
    }

    async fn insert_job(&self, status: &str, lease_until_offset_s: Option<i64>) -> String {
        let id = format!(
            "20261205-{}",
            &uuid::Uuid::new_v4().simple().to_string()[..16]
        );
        let code = format!(
            "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. IDEM.\n       PROCEDURE DIVISION.\n           DISPLAY \"{}\".\n           STOP RUN.\n",
            id
        );
        sqlx::query(
            "INSERT INTO migration_job (id, created_at, updated_at, status, source_language, target_language, code_sha256, source_code, metrics_json, lease_owner, lease_until) VALUES (?, UTC_TIMESTAMP(3), UTC_TIMESTAMP(3), ?, 'cobol', 'java', REPEAT('0', 64), ?, '{}', ?, IF(? IS NULL, NULL, UTC_TIMESTAMP(3) + INTERVAL ? SECOND))",
        )
        .bind(&id)
        .bind(status)
        .bind(code)
        .bind(lease_until_offset_s.map(|_| "worker-muerto:000000000000"))
        .bind(lease_until_offset_s)
        .bind(lease_until_offset_s.unwrap_or(0))
        .execute(self.pool())
        .await
        .expect("insertar job");
        id
    }

    async fn scalar(&self, sql: &'static str, id: &str) -> i64 {
        let (value,): (i64,) = sqlx::query_as(sql)
            .bind(id)
            .fetch_one(self.pool())
            .await
            .expect("consulta");
        value
    }

    async fn status(&self, id: &str) -> String {
        let (value,): (String,) = sqlx::query_as("SELECT status FROM migration_job WHERE id = ?")
            .bind(id)
            .fetch_one(self.pool())
            .await
            .expect("estado");
        value
    }

    async fn results(&self, id: &str) -> i64 {
        self.scalar(
            "SELECT COUNT(*) FROM migration_event WHERE job_id = ? AND message LIKE 'Resultado registrado%'",
            id,
        )
        .await
    }

    async fn runs(&self, id: &str) -> i64 {
        self.scalar(
            "SELECT CAST(runs AS SIGNED) FROM migration_job WHERE id = ?",
            id,
        )
        .await
    }

    async fn stop(self) {
        self.pool().close().await;
        sqlx::query(AssertSqlSafe(format!("DROP DATABASE {}", self.database)))
            .execute(&self.admin)
            .await
            .expect("borrar base");
    }
}

async fn migrate(pool: &MySqlPool) {
    let dir =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../api/src/main/resources/db/migration");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .expect("migraciones")
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().is_some_and(|ext| ext == "sql"))
        .collect();
    files.sort_by_key(|path| {
        path.file_name()
            .and_then(|name| name.to_str())
            .and_then(|name| name.trim_start_matches('V').split("__").next())
            .and_then(|version| version.parse::<u32>().ok())
            .unwrap_or(0)
    });
    for file in files {
        let text = std::fs::read_to_string(&file).expect("leer migración");
        for statement in text.split(';').map(str::trim).filter(|s| !s.is_empty()) {
            sqlx::query(AssertSqlSafe(statement.to_string()))
                .execute(pool)
                .await
                .unwrap_or_else(|error| panic!("{}: {error}", file.display()));
        }
    }
}

macro_rules! harness {
    () => {
        match Harness::start().await {
            Some(harness) => harness,
            None => {
                eprintln!("TEST_MYSQL_ADMIN_URL o TEST_VALKEY_URL no definidos; prueba omitida");
                return;
            }
        }
    };
}

fn message(id: &str, stream_id: &str) -> Message {
    Message {
        stream_id: stream_id.to_string(),
        job_id: id.to_string(),
        traceparent: None,
        project: false,
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_same_message_twice_is_processed_once() {
    let harness = harness!();
    let id = harness.insert_job("queued", None).await;
    let first = harness.pipeline.clone();
    let second = harness.pipeline.clone();
    let (a, b) = tokio::join!(
        async { first.run(&id, None).await.expect("run a") },
        async { second.run(&id, None).await.expect("run b") }
    );
    let mut outcomes = [a, b];
    outcomes.sort_by_key(|outcome| *outcome as u8);
    assert_eq!(outcomes[0], RunOutcome::Processed, "{outcomes:?}");
    assert!(
        matches!(outcomes[1], RunOutcome::Leased | RunOutcome::Finished),
        "{outcomes:?}"
    );
    assert_eq!(
        harness.pipeline.run(&id, None).await.expect("run c"),
        RunOutcome::Finished
    );
    handle(harness.pipeline.clone(), message(&id, "0-1")).await;
    handle(harness.pipeline.clone(), message(&id, "0-2")).await;
    assert_eq!(harness.status(&id).await, "done");
    assert_eq!(harness.runs(&id).await, 1);
    assert_eq!(harness.results(&id).await, 1);
    assert_eq!(
        harness
            .scalar(
                "SELECT COUNT(*) FROM migration_event WHERE job_id = ? AND message LIKE 'Traducción % iniciada%'",
                &id
            )
            .await,
        1
    );
    harness.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_expired_lease_is_taken_over() {
    let harness = harness!();
    let id = harness.insert_job("running", Some(-5)).await;
    assert_eq!(
        harness.pipeline.run(&id, None).await.expect("run"),
        RunOutcome::Processed
    );
    assert_eq!(harness.status(&id).await, "done");
    assert_eq!(harness.runs(&id).await, 1);
    assert_eq!(harness.results(&id).await, 1);
    harness.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_live_lease_is_respected() {
    let harness = harness!();
    let id = harness.insert_job("running", Some(60)).await;
    assert_eq!(
        harness.pipeline.run(&id, None).await.expect("run"),
        RunOutcome::Leased
    );
    assert_eq!(harness.status(&id).await, "running");
    assert_eq!(harness.results(&id).await, 0);
    harness.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_stale_owner_cannot_overwrite_the_new_owner() {
    let harness = harness!();
    let id = harness.insert_job("queued", None).await;
    let store = &harness.pipeline.store;
    let metrics = migrador_worker::model::JobMetrics::default();
    assert!(
        store
            .claim(Table::Job, &id, "viejo", Duration::from_secs(30), None)
            .await
            .expect("claim viejo")
    );
    assert!(
        !store
            .claim(Table::Job, &id, "nuevo", Duration::from_secs(30), None)
            .await
            .expect("claim con lease vigente")
    );
    sqlx::query(
        "UPDATE migration_job SET lease_until = UTC_TIMESTAMP(3) - INTERVAL 1 SECOND WHERE id = ?",
    )
    .bind(&id)
    .execute(harness.pool())
    .await
    .expect("vencer lease");
    assert!(
        store
            .claim(Table::Job, &id, "nuevo", Duration::from_secs(30), None)
            .await
            .expect("claim nuevo")
    );
    let finish = |lease: Option<&'static str>, status| Finish {
        job_id: &id,
        lease,
        status,
        metrics: &metrics,
        result: None,
        error: Some("x"),
        cache_hit: false,
    };
    assert!(
        !store
            .finish(finish(Some("viejo"), JobStatus::Failed))
            .await
            .expect("finish viejo")
    );
    assert!(
        !store
            .finish(finish(None, JobStatus::Failed))
            .await
            .expect("dlq con lease vigente")
    );
    assert!(
        store
            .finish(finish(Some("nuevo"), JobStatus::Failed))
            .await
            .expect("finish nuevo")
    );
    assert!(
        !store
            .finish(finish(None, JobStatus::Failed))
            .await
            .expect("dlq sobre terminado")
    );
    assert_eq!(harness.results(&id).await, 1);
    assert_eq!(harness.runs(&id).await, 2);
    harness.stop().await;
}
