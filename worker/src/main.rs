use std::sync::{Arc, LazyLock};
use std::time::Duration;

use anyhow::Result;
use axum::Router;
use axum::http::StatusCode;
use axum::routing::get;
use chrono::Utc;
use serde_json::json;
use tokio::signal::unix::{SignalKind, signal};
use tokio::sync::watch;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

use migrador_worker::config::Config;
use migrador_worker::model::ENGINE_VERSION;
use migrador_worker::store::Store;
use migrador_worker::telemetry::{
    METRICS, logs_otlp_enabled, otlp_logs, start_logs, start_tracing,
};
use migrador_worker::valkey::{
    CATALOG_KEY, ENGINE_VERSION_KEY, PROJECT_SAMPLES_KEY, SAMPLES_KEY, Valkey,
};
use migrador_worker::worker::{Pipeline, consume};
use migrador_worker::{catalog, cli, samples};

async fn serve_metrics(
    port: u16,
    store: Store,
    valkey: Valkey,
    shutdown: watch::Receiver<bool>,
) -> Result<()> {
    let app = Router::new()
        .route("/metrics", get(|| async { METRICS.render() }))
        .route(
            "/health",
            get(move || {
                let store = store.clone();
                let valkey = valkey.clone();
                async move {
                    let db = store.ping().await;
                    let cache = valkey.ping().await;
                    let healthy = db && cache;
                    let status = if healthy {
                        StatusCode::OK
                    } else {
                        StatusCode::SERVICE_UNAVAILABLE
                    };
                    let body = json!({
                        "status": if healthy { "ok" } else { "degraded" },
                        "db": db,
                        "cache": cache,
                    });
                    (status, axum::Json(body))
                }
            }),
        );
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await?;
    let mut shutdown = shutdown;
    axum::serve(listener, app)
        .with_graceful_shutdown(async move {
            let _ = shutdown.changed().await;
        })
        .await?;
    Ok(())
}

async fn heartbeat(config: Arc<Config>, valkey: Valkey, mut shutdown: watch::Receiver<bool>) {
    let started_at = Utc::now().to_rfc3339();
    loop {
        let info = json!({
            "id": config.worker_id,
            "version": ENGINE_VERSION,
            "concurrency": config.concurrency,
            "startedAt": started_at,
        });
        let now_ms = Utc::now().timestamp_millis();
        if let Err(error) = valkey.heartbeat(&config.worker_id, &info, now_ms).await {
            tracing::warn!(%error, "heartbeat fallido");
        }
        if let Ok(depth) = valkey.depth().await {
            METRICS.queue_depth.set(depth);
        }
        if let Ok(depth) = valkey.dlq_depth().await {
            METRICS.dlq_depth.set(depth);
        }
        tokio::select! {
            _ = tokio::time::sleep(Duration::from_secs(10)) => {}
            _ = shutdown.changed() => {
                let _ = valkey.retire(&config.worker_id).await;
                return;
            }
        }
    }
}

async fn publish(valkey: &Valkey) -> Result<()> {
    valkey
        .set_raw(CATALOG_KEY, &catalog::catalog_json())
        .await?;
    valkey
        .set_raw(SAMPLES_KEY, &samples::samples_json())
        .await?;
    valkey
        .set_raw(
            PROJECT_SAMPLES_KEY,
            &migrador_worker::project_samples::projects_json(),
        )
        .await?;
    valkey.set_raw(ENGINE_VERSION_KEY, ENGINE_VERSION).await?;
    Ok(())
}

async fn serve() -> Result<()> {
    let config = Arc::new(Config::from_env());
    let logs_on = logs_otlp_enabled();
    let logs = start_logs(&config, logs_on);
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .with(tracing_subscriber::fmt::layer().json())
        .with(logs.as_ref().map(otlp_logs))
        .init();
    if logs_on && logs.is_none() {
        tracing::warn!(
            "L2M_LOGS_OTLP=true sin OTEL_EXPORTER_OTLP_ENDPOINT: los logs solo salen por stdout"
        );
    }
    let tracer = start_tracing(&config);
    LazyLock::force(&METRICS);
    let store =
        Store::connect(&config.database_url, (config.concurrency as u32 * 2).max(4)).await?;
    let valkey = Valkey::connect(&config.valkey_url).await?;
    valkey.ensure_group().await?;
    publish(&valkey).await?;
    tracing::info!(
        worker = %config.worker_id,
        version = ENGINE_VERSION,
        concurrency = config.concurrency,
        project_files = config.project_file_concurrency,
        lease_ms = config.lease.as_millis() as u64,
        "worker listo"
    );
    let (stop, shutdown) = watch::channel(false);
    let pipeline = Arc::new(Pipeline {
        config: config.clone(),
        store: store.clone(),
        valkey: valkey.clone(),
    });
    let metrics = tokio::spawn(serve_metrics(
        config.metrics_port,
        store,
        valkey.clone(),
        shutdown.clone(),
    ));
    let beat = tokio::spawn(heartbeat(config.clone(), valkey, shutdown.clone()));
    let worker = tokio::spawn(consume(pipeline, shutdown));
    let mut terminate = signal(SignalKind::terminate())?;
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {}
        _ = terminate.recv() => {}
    }
    tracing::info!("apagando: se terminan las traducciones en curso");
    let _ = stop.send(true);
    let _ = worker.await;
    let _ = beat.await;
    let _ = metrics.await;
    if let Some(provider) = tracer {
        let _ = provider.shutdown();
    }
    if let Some(provider) = logs {
        let _ = provider.shutdown();
    }
    Ok(())
}

fn main() -> Result<()> {
    migrador_worker::engine::project::set_file_concurrency(
        migrador_worker::config::file_concurrency_from_env(),
    );
    let args: Vec<String> = std::env::args().skip(1).collect();
    if cli::is_command(&args) {
        std::process::exit(cli::run(&args));
    }
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?
        .block_on(serve())
}
