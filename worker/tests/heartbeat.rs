use migrador_worker::valkey::{
    DLQ, HEARTBEAT_TTL_SECONDS, Valkey, WORKERS_INDEX, client, worker_key,
};
use redis::AsyncCommands;
use serde_json::json;

#[tokio::test]
async fn heartbeat_indexes_the_worker_and_retire_removes_it() {
    let Ok(url) = std::env::var("TEST_VALKEY_URL") else {
        return;
    };
    let valkey = Valkey::connect(&url).await.expect("valkey");
    let mut raw = client(&url)
        .expect("url")
        .get_multiplexed_async_connection()
        .await
        .expect("conexion");
    let id = format!(
        "prueba-{}",
        &uuid::Uuid::new_v4().simple().to_string()[..10]
    );
    let info = json!({ "id": id, "version": "test", "concurrency": 1, "startedAt": "2026-12-05T00:00:00Z" });

    valkey.heartbeat(&id, &info, 1_000).await.expect("latido");
    valkey
        .heartbeat(&id, &info, 2_000)
        .await
        .expect("segundo latido");

    let score: Option<f64> = raw.zscore(WORKERS_INDEX, &id).await.expect("zscore");
    assert_eq!(score, Some(2_000.0));
    let ttl: i64 = raw.ttl(worker_key(&id)).await.expect("ttl");
    assert!(ttl > 0 && ttl <= HEARTBEAT_TTL_SECONDS as i64, "ttl {ttl}");
    let stored: String = raw.get(worker_key(&id)).await.expect("get");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&stored).unwrap(),
        info
    );

    valkey.retire(&id).await.expect("retiro");
    let score: Option<f64> = raw.zscore(WORKERS_INDEX, &id).await.expect("zscore");
    assert_eq!(score, None);
    let exists: bool = raw.exists(worker_key(&id)).await.expect("exists");
    assert!(!exists);
}

#[tokio::test]
async fn dlq_depth_counts_the_dead_letter_stream() {
    let Ok(url) = std::env::var("TEST_VALKEY_URL") else {
        return;
    };
    let valkey = Valkey::connect(&url).await.expect("valkey");
    let mut raw = client(&url)
        .expect("url")
        .get_multiplexed_async_connection()
        .await
        .expect("conexion");
    let before: i64 = raw.xlen(DLQ).await.expect("xlen");
    assert_eq!(valkey.dlq_depth().await.expect("dlq"), before);
    let id: String = raw
        .xadd(DLQ, "*", &[("id", "prueba-dlq"), ("reason", "test")])
        .await
        .expect("xadd");
    assert_eq!(valkey.dlq_depth().await.expect("dlq"), before + 1);
    let _: i64 = raw.xdel(DLQ, &[&id]).await.expect("xdel");
}
