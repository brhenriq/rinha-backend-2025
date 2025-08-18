pub mod database;
pub mod models;
pub mod modules;
pub mod shared;

#[macro_use]
extern crate log;

use crate::{
    models::PaymentRequest,
    modules::check_services::check_services,
    shared::redis_pool::{Msg, consume, create_pool, produce_batch},
};
use actix_web::{
    App, HttpServer,
    web::{self},
};
use deadpool_redis::Pool;
use dotenv::dotenv;
use serde_json::json;
use std::{env, time::Duration};
use tokio::sync::mpsc::{self, UnboundedReceiver, UnboundedSender};

pub fn produce_event(sender: &UnboundedSender<PaymentRequest>, msg: PaymentRequest) {
    let _ = sender.send(msg);
}

pub async fn consume_event(mut receiver: UnboundedReceiver<PaymentRequest>, pool: &Pool) {
    let mut buffer = Vec::new();
    let batch_size = 10;
    let batch_timeout = Duration::from_millis(2);

    loop {
        tokio::select! {
            maybe_msg = receiver.recv() => {
                if let Some(msg) = maybe_msg {
                    buffer.push(json!(Msg {
                        a: msg.amount,
                        c: msg.correlationId
                    }).to_string());

                    if buffer.len() >= batch_size {
                        let _ = produce_batch(&pool, &mut buffer).await;
                        buffer.clear();
                    }
                } else {
                    if !buffer.is_empty() {
                        let _ = produce_batch(&pool, &mut buffer).await;
                        buffer.clear();
                    }
                    break;
                }
            },
            _ = tokio::time::sleep(batch_timeout), if !buffer.is_empty() => {
                let _ = produce_batch(&pool, &mut buffer).await;
                buffer.clear();
            }
        }
    }
}
#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));
    let api_default = env::var("PAYMENT_API").expect("PAYMENT_API NOT SET");
    let api_fallback = env::var("PAYMENT_API_FALLBACK").expect("PAYMENT_API_FALLBACK is not set");
    let redis_url = env::var("REDIS_URL").expect("REDIS_URL is not set");
    let consumers = env::var("CONSUMERS")
        .expect("CONSUMERS NOT SET")
        .parse::<usize>()
        .unwrap_or(std::thread::available_parallelism().unwrap().get());
    let min_response_time = env::var("MIN_RESPONSE_TIME")
        .expect("MIN_RESPONSE_TIME NOT SET")
        .parse::<i32>()
        .unwrap_or(500);
    let margin = env::var("MARGIN_TIME")
        .expect("MARGIN_TIME NOT SET")
        .parse::<i32>()
        .unwrap_or(1000);

    let pool = create_pool(redis_url).await;

    let (tx, rx) = mpsc::unbounded_channel::<PaymentRequest>();

    let service_pool = pool.clone();
    actix_rt::spawn(async move { check_services(api_default, api_fallback, &service_pool).await });

    let mpsc_pool = pool.clone();
    actix_rt::spawn(async move { consume_event(rx, &mpsc_pool).await });
    for _i in 0..(consumers) {
        let consumer_pool = pool.clone();
        actix_rt::spawn(async move { consume(&consumer_pool, min_response_time, margin).await });
    }

    let tx_data = web::Data::new(tx);

    HttpServer::new(move || {
        App::new()
            .app_data(tx_data.clone())
            .service(shared::routes::healthcheck)
            .service(shared::routes::payments)
            .service(shared::routes::summary)
            .service(shared::routes::purge)
    })
    .bind(("0.0.0.0", 9999))?
    .run()
    .await
}
