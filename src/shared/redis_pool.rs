use std::time::Duration;

use crate::modules::process::process;
use deadpool::managed::{PoolConfig, QueueMode, Timeouts};
use deadpool_redis::{Config, Pool, Runtime, redis::AsyncCommands};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct Msg {
    pub c: String, // correlationId
    pub a: f64,    // amount
}

pub async fn create_pool(redis_url: String) -> Pool {
    let mut cfg = Config::from_url(redis_url);
    cfg.pool = Some(PoolConfig {
        max_size: 250,
        timeouts: Timeouts {
            wait: Some(Duration::from_secs(2)),
            create: Some(Duration::from_secs(2)),
            recycle: Some(Duration::from_secs(30)),
        },
        queue_mode: QueueMode::Fifo,
    });
    cfg.create_pool(Some(Runtime::Tokio1))
        .expect("ERROR ON CREATE REDIS POOL")
}

pub async fn produce(pool: &Pool, msg: &String) -> Result<(), Box<dyn std::error::Error>> {
    let mut conn = pool.get().await?;
    let _: () = conn.rpush("payments", msg).await?;
    Ok(())
}

pub async fn produce_batch(
    pool: &Pool,
    msg: &Vec<String>,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut conn = pool.get().await?;
    let _: () = conn.rpush("payments", msg).await?;
    Ok(())
}

pub async fn consume(
    pool: &Pool,
    min_response_time: i32,
    margin: i32,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut conn = pool.get().await?;
    loop {
        let result: Option<(String, String)> = conn.blpop("payments", 0.0).await?;
        if let Some((_queue, msg)) = result {
            let status = process(&msg, pool, min_response_time, margin).await;

            if !status {
                let _ = produce(&pool, &msg);
            }
        }
    }
}

pub async fn set_value(
    pool: &Pool,
    key: &str,
    value: String,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut conn = pool.get().await?;
    let _: () = conn.set(key, value).await?;
    Ok(())
}

pub async fn get_value(
    pool: &Pool,
    key: &str,
) -> Result<Option<String>, Box<dyn std::error::Error>> {
    let mut conn = pool.get().await?;
    let value: Option<String> = conn.get(key).await?;
    Ok(value)
}
