use anyhow::{Context as _, Result};
use redis::aio::{ConnectionManager, ConnectionManagerConfig};
use redis::streams::{
    StreamAutoClaimOptions, StreamAutoClaimReply, StreamId, StreamMaxlen, StreamReadOptions,
    StreamReadReply,
};
use redis::{AsyncCommands, RedisResult};
use serde::Serialize;

pub const STREAM: &str = "migrador:jobs";
pub const DLQ: &str = "migrador:jobs:dlq";
pub const GROUP: &str = "workers";
pub const CATALOG_KEY: &str = "migrador:catalog";
pub const SAMPLES_KEY: &str = "migrador:samples";
pub const PROJECT_SAMPLES_KEY: &str = "migrador:samples:projects";
pub const ENGINE_VERSION_KEY: &str = "migrador:engine:version";
pub const RESULT_PREFIX: &str = "migrador:result:";
pub const PROJECT_RESULT_PREFIX: &str = "migrador:result:project:";
pub const WORKER_PREFIX: &str = "migrador:workers:";
pub const WORKERS_INDEX: &str = "migrador:workers:index";
pub const HEARTBEAT_TTL_SECONDS: u64 = 30;
pub const DLQ_MAXLEN: usize = 10_000;
pub const SUMMARY_KEY: &str = "migrador:api:summary";
const ATTEMPTS_KEY: &str = "migrador:attempts";

#[derive(Debug, Clone)]
pub struct Message {
    pub stream_id: String,
    pub job_id: String,
    pub traceparent: Option<String>,
    pub project: bool,
}

fn to_message(entry: &StreamId) -> Option<Message> {
    Some(Message {
        stream_id: entry.id.clone(),
        job_id: entry.get("id")?,
        traceparent: entry.get("traceparent"),
        project: entry.get::<String>("kind").as_deref() == Some("project"),
    })
}

pub fn worker_key(worker_id: &str) -> String {
    format!("{WORKER_PREFIX}{worker_id}")
}

pub fn heartbeat_pipeline(worker_id: &str, info: &str, now_ms: i64) -> redis::Pipeline {
    let mut pipe = redis::pipe();
    pipe.atomic()
        .set_ex(worker_key(worker_id), info, HEARTBEAT_TTL_SECONDS)
        .ignore()
        .zadd(WORKERS_INDEX, worker_id, now_ms)
        .ignore();
    pipe
}

pub fn retire_pipeline(worker_id: &str) -> redis::Pipeline {
    let mut pipe = redis::pipe();
    pipe.atomic()
        .del(worker_key(worker_id))
        .ignore()
        .zrem(WORKERS_INDEX, worker_id)
        .ignore();
    pipe
}

#[derive(Clone)]
pub struct Valkey {
    conn: ConnectionManager,
    reader: ConnectionManager,
}

pub fn client(url: &str) -> Result<redis::Client> {
    redis::Client::open(url).context("URL de Valkey inválida")
}

impl Valkey {
    pub async fn connect(url: &str) -> Result<Self> {
        let client = client(url)?;
        let conn = ConnectionManager::new(client.clone())
            .await
            .context("conectar a Valkey")?;
        let reader = ConnectionManager::new_with_config(
            client,
            ConnectionManagerConfig::new().set_response_timeout(None),
        )
        .await
        .context("conectar a Valkey para lecturas bloqueantes")?;
        Ok(Self { conn, reader })
    }

    pub async fn ensure_group(&self) -> Result<()> {
        let mut conn = self.conn.clone();
        let created: RedisResult<()> = conn.xgroup_create_mkstream(STREAM, GROUP, "0").await;
        match created {
            Ok(()) => Ok(()),
            Err(error) if error.to_string().contains("BUSYGROUP") => Ok(()),
            Err(error) => Err(error.into()),
        }
    }

    pub async fn read(&self, consumer: &str, block_ms: usize) -> Result<Option<Message>> {
        let mut conn = self.reader.clone();
        let options = StreamReadOptions::default()
            .group(GROUP, consumer)
            .count(1)
            .block(block_ms);
        let reply: Option<StreamReadReply> =
            conn.xread_options(&[STREAM], &[">"], &options).await?;
        Ok(reply
            .and_then(|reply| reply.keys.into_iter().next())
            .and_then(|key| key.ids.first().and_then(to_message)))
    }

    pub async fn own_pending(&self, consumer: &str) -> Result<Vec<Message>> {
        let mut conn = self.conn.clone();
        let options = StreamReadOptions::default()
            .group(GROUP, consumer)
            .count(10);
        let reply: Option<StreamReadReply> =
            conn.xread_options(&[STREAM], &["0"], &options).await?;
        Ok(reply
            .and_then(|reply| reply.keys.into_iter().next())
            .map(|key| key.ids.iter().filter_map(to_message).collect())
            .unwrap_or_default())
    }

    pub async fn claim_stale(&self, consumer: &str, idle_ms: u64) -> Result<Vec<Message>> {
        let mut conn = self.conn.clone();
        let reply: StreamAutoClaimReply = conn
            .xautoclaim_options(
                STREAM,
                GROUP,
                consumer,
                idle_ms,
                "0-0",
                StreamAutoClaimOptions::default().count(10),
            )
            .await?;
        Ok(reply.claimed.iter().filter_map(to_message).collect())
    }

    pub async fn attempt(&self, job_id: &str) -> Result<i64> {
        let mut conn = self.conn.clone();
        Ok(conn.hincr(ATTEMPTS_KEY, job_id, 1).await?)
    }

    pub async fn ack(&self, message: &Message) -> Result<()> {
        let mut conn = self.conn.clone();
        let _: i64 = conn.xack(STREAM, GROUP, &[&message.stream_id]).await?;
        let _: i64 = conn.xdel(STREAM, &[&message.stream_id]).await?;
        let _: i64 = conn.hdel(ATTEMPTS_KEY, &message.job_id).await?;
        Ok(())
    }

    pub async fn dead_letter(&self, message: &Message, reason: &str) -> Result<()> {
        let mut conn = self.conn.clone();
        let _: String = conn
            .xadd_maxlen(
                DLQ,
                StreamMaxlen::Approx(DLQ_MAXLEN),
                "*",
                &[
                    ("id", message.job_id.as_str()),
                    ("kind", if message.project { "project" } else { "file" }),
                    ("reason", reason),
                ],
            )
            .await?;
        self.ack(message).await
    }

    pub async fn depth(&self) -> Result<i64> {
        let mut conn = self.conn.clone();
        Ok(conn.xlen(STREAM).await?)
    }

    pub async fn dlq_depth(&self) -> Result<i64> {
        let mut conn = self.conn.clone();
        Ok(conn.xlen(DLQ).await?)
    }

    pub async fn set_json<T: Serialize>(
        &self,
        key: &str,
        value: &T,
        ttl_seconds: Option<u64>,
    ) -> Result<()> {
        let mut conn = self.conn.clone();
        let text = serde_json::to_string(value)?;
        match ttl_seconds {
            Some(ttl) => conn.set_ex::<_, _, ()>(key, text, ttl).await?,
            None => conn.set::<_, _, ()>(key, text).await?,
        }
        Ok(())
    }

    pub async fn heartbeat<T: Serialize>(
        &self,
        worker_id: &str,
        info: &T,
        now_ms: i64,
    ) -> Result<()> {
        let mut conn = self.conn.clone();
        let text = serde_json::to_string(info)?;
        heartbeat_pipeline(worker_id, &text, now_ms)
            .query_async::<()>(&mut conn)
            .await?;
        Ok(())
    }

    pub async fn retire(&self, worker_id: &str) -> Result<()> {
        let mut conn = self.conn.clone();
        retire_pipeline(worker_id)
            .query_async::<()>(&mut conn)
            .await?;
        Ok(())
    }

    pub async fn set_raw(&self, key: &str, value: &str) -> Result<()> {
        let mut conn = self.conn.clone();
        conn.set::<_, _, ()>(key, value).await?;
        Ok(())
    }

    pub async fn get_string(&self, key: &str) -> Result<Option<String>> {
        let mut conn = self.conn.clone();
        Ok(conn.get(key).await?)
    }

    pub async fn delete(&self, key: &str) -> Result<()> {
        let mut conn = self.conn.clone();
        let _: i64 = conn.del(key).await?;
        Ok(())
    }

    pub async fn ping(&self) -> bool {
        let mut conn = self.conn.clone();
        redis::cmd("PING")
            .query_async::<String>(&mut conn)
            .await
            .is_ok()
    }
}

#[cfg(test)]
mod heartbeat_tests {
    use super::{WORKERS_INDEX, heartbeat_pipeline, retire_pipeline, worker_key};

    fn packed(pipe: &redis::Pipeline) -> String {
        String::from_utf8(pipe.get_packed_pipeline()).expect("utf8")
    }

    #[test]
    fn heartbeat_sets_the_ttl_key_and_indexes_the_worker() {
        let text = packed(&heartbeat_pipeline("w-1", "{}", 1_765_000_000_000));
        assert!(text.contains("MULTI"), "{text}");
        assert!(text.contains("SETEX"), "{text}");
        assert!(text.contains(&worker_key("w-1")), "{text}");
        let zadd = text.find("ZADD").expect("ZADD");
        let tail = &text[zadd..];
        assert!(tail.contains(WORKERS_INDEX), "{tail}");
        assert!(tail.contains("1765000000000"), "{tail}");
        assert!(tail.contains("w-1"), "{tail}");
        assert!(text.contains("EXEC"), "{text}");
    }

    #[test]
    fn retire_removes_the_key_and_the_index_entry() {
        let text = packed(&retire_pipeline("w-1"));
        assert!(text.contains("DEL"), "{text}");
        assert!(text.contains("ZREM"), "{text}");
        assert!(text.contains(WORKERS_INDEX), "{text}");
    }

    #[test]
    fn the_index_lives_beside_the_worker_keys() {
        assert_eq!(worker_key("abc"), "migrador:workers:abc");
        assert!(WORKERS_INDEX.starts_with(super::WORKER_PREFIX));
    }
}

#[cfg(test)]
mod url_tests {
    use redis::ConnectionAddr;

    use super::client;

    #[test]
    fn accepts_plain_and_tls_urls() {
        let plain = client("redis://localhost:6379").expect("redis://");
        assert!(matches!(
            plain.get_connection_info().addr(),
            ConnectionAddr::Tcp(host, 6379) if host == "localhost"
        ));
        let tls = client("rediss://cache.example.internal:6379").expect("rediss://");
        assert!(matches!(
            tls.get_connection_info().addr(),
            ConnectionAddr::TcpTls { host, port: 6379, .. } if host == "cache.example.internal"
        ));
    }
}
