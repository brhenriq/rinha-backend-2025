use std::time::Duration;

use chrono::{SecondsFormat, Utc};
use deadpool_redis::Pool;
use serde_json::from_str;

use crate::{
    models::{HealthCheckStatus, SendPayment},
    modules::check_services::decide_endpoint,
    shared::{
        db::save_payment,
        redis_pool::{Msg, get_value},
        request::send_payment,
    },
};

pub async fn process(msg: &String, pool: &Pool, min_response_time: i32, margin: i32) -> bool {
    let status_default = get_value(pool, &"healthcheck:default").await;
    let default_status: Option<HealthCheckStatus>;

    default_status = match status_default {
        Err(_) => None,
        Ok(status) => match status {
            Some(val) => {
                let data: Option<HealthCheckStatus> = from_str(&val).unwrap();
                data
            }
            None => None,
        },
    };

    let status_fallback = get_value(pool, &"healthcheck:fallback").await;
    let fallback_status: Option<HealthCheckStatus>;

    fallback_status = match status_fallback {
        Err(_) => None,
        Ok(status) => match status {
            Some(val) => {
                let data: Option<HealthCheckStatus> = from_str(&val).unwrap();
                data
            }
            None => None,
        },
    };

    let endpoint = decide_endpoint(
        default_status,
        fallback_status,
        min_response_time,
        margin,
        5,
    );

    let data: Msg = from_str(&msg).unwrap();

    for _i in 0..5 {
        let requested_at = Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true);
        let result = send_payment(
            SendPayment {
                amount: data.a.clone(),
                correlation_id: data.c.clone(),
                requested_at: requested_at.clone(),
            },
            endpoint.principal.clone(),
        )
        .await;

        if result {
            save_payment(
                &data.c,
                &data.a,
                &requested_at.clone(),
                &endpoint.principal.processor.clone(),
            )
            .await;

            return true;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }

    let requested_at = Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true);
    let result = send_payment(
        SendPayment {
            amount: data.a.clone(),
            correlation_id: data.c.clone(),
            requested_at: requested_at.clone(),
        },
        endpoint.second.clone(),
    )
    .await;

    if result {
        save_payment(&data.c, &data.a, &requested_at, &endpoint.second.processor).await;
        return true;
    }

    return false;
}
