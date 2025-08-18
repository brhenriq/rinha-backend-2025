use crate::{
    models::{Endpoint, HealthCheckStatus},
    shared::{
        redis_pool::{get_value, set_value},
        request::check_status,
    },
};
use deadpool_redis::Pool;
use serde_json::from_str;
use std::{env, time::Duration};
use tokio::time::sleep;

pub async fn check_services(api_default: String, api_fallback: String, pool: &Pool) {
    loop {
        info!("CHECKING SERVICE STATUS");
        let now = chrono::Utc::now().timestamp();
        let status_default = get_value(pool, "healthcheck:default").await;
        match status_default {
            Err(_) => (),
            Ok(status) => match status {
                Some(val) => {
                    let data: HealthCheckStatus = from_str(&val).unwrap();

                    if now - data.timestamp >= 5 {
                        let default_status = check_status(&api_default).await;
                        let _ = set_value(
                            &pool,
                            "healthcheck:default",
                            serde_json::to_string(&HealthCheckStatus {
                                failing: default_status.failing,
                                min_response_time: default_status.min_response_time,
                                timestamp: now,
                            })
                            .unwrap(),
                        )
                        .await;
                    }
                }
                None => {
                    let default_status = check_status(&api_default).await;
                    let _ = set_value(
                        &pool,
                        &"healthcheck:default",
                        serde_json::to_string(&HealthCheckStatus {
                            failing: default_status.failing,
                            min_response_time: default_status.min_response_time,
                            timestamp: now,
                        })
                        .unwrap(),
                    )
                    .await;
                }
            },
        };

        let status_fallback = get_value(pool, &"healthcheck:fallback").await;
        match status_fallback {
            Err(_) => (),
            Ok(status) => match status {
                Some(val) => {
                    let data: HealthCheckStatus = from_str(&val).unwrap();

                    if now - data.timestamp >= 5 {
                        let default_status = check_status(&api_fallback).await;
                        let _ = set_value(
                            &pool,
                            "healthcheck:fallback",
                            serde_json::to_string(&HealthCheckStatus {
                                failing: default_status.failing,
                                min_response_time: default_status.min_response_time,
                                timestamp: now,
                            })
                            .unwrap(),
                        )
                        .await;
                    }
                }
                None => {
                    let default_status = check_status(&api_fallback).await;
                    let _ = set_value(
                        &pool,
                        &"healthcheck:fallback",
                        serde_json::to_string(&HealthCheckStatus {
                            failing: default_status.failing,
                            min_response_time: default_status.min_response_time,
                            timestamp: now,
                        })
                        .unwrap(),
                    )
                    .await;
                }
            },
        };

        sleep(Duration::from_millis(5000)).await;
    }
}

pub struct EndpointSelection {
    pub principal: Endpoint,
    pub second: Endpoint,
}

pub fn decide_endpoint(
    default: Option<HealthCheckStatus>,
    fallback: Option<HealthCheckStatus>,
    latency_threshold: i32,
    latency_margin: i32,
    max_cache_age: i64,
) -> EndpointSelection {
    let now = chrono::Utc::now().timestamp();
    let def = Endpoint {
        processor: "default".to_string(),
        url: env::var("PAYMENT_API").expect("PAYMENT_API is not set"),
    };
    let fal = Endpoint {
        processor: "fallback".to_string(),
        url: env::var("PAYMENT_API_FALLBACK").expect("PAYMENT_API_FALLBACK is not set"),
    };

    let is_valid = |s: &HealthCheckStatus| now - s.timestamp <= max_cache_age;

    match (default, fallback) {
        (Some(d), Some(f)) if is_valid(&d) && is_valid(&f) => match (d.failing, f.failing) {
            (false, true) => EndpointSelection {
                principal: def,
                second: fal,
            },
            (true, false) => EndpointSelection {
                principal: fal,
                second: def,
            },
            (false, false) => {
                if d.min_response_time < f.min_response_time {
                    return EndpointSelection {
                        principal: def,
                        second: fal,
                    };
                }
                if d.min_response_time <= latency_threshold {
                    let diff = f.min_response_time - d.min_response_time;
                    if diff > latency_margin {
                        return EndpointSelection {
                            principal: fal,
                            second: def,
                        };
                    } else {
                        return EndpointSelection {
                            principal: def,
                            second: fal,
                        };
                    }
                } else {
                    return EndpointSelection {
                        principal: fal,
                        second: def,
                    };
                }
            }
            (true, true) => {
                if d.min_response_time <= latency_threshold {
                    let diff = f.min_response_time - d.min_response_time;
                    if diff > latency_margin {
                        return EndpointSelection {
                            second: fal,
                            principal: def,
                        };
                    } else {
                        return EndpointSelection {
                            principal: fal,
                            second: def,
                        };
                    }
                } else {
                    return EndpointSelection {
                        principal: fal,
                        second: def,
                    };
                }
            }
        },
        (Some(d), _) if is_valid(&d) && !d.failing => EndpointSelection {
            principal: def,
            second: fal,
        },
        (_, Some(f)) if is_valid(&f) && !f.failing => EndpointSelection {
            principal: fal,
            second: def,
        },
        _ => EndpointSelection {
            principal: def,
            second: fal,
        },
    }
}
