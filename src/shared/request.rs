use crate::{
    models::{Endpoint, HealthCheck, SendPayment},
    shared::http_client::get_http_client,
};
use serde_json::json;

pub async fn send_payment(data: SendPayment, endpoint: Endpoint) -> bool {
    let client = get_http_client();

    let url = format!("{}/payments", endpoint.url);

    let res = client
        .post(&url)
        .json(&json!({
            "correlationId": data.correlation_id,
            "amount": data.amount,
            "requestedAt": data.requested_at
        }))
        .send()
        .await;

    match res {
        Ok(re) => {
            if re.status() == 200 {
                true
            } else {
                false
            }
        }
        Err(_) => false,
    }
}

pub async fn check_status(endpoint: &str) -> HealthCheck {
    let client = get_http_client();

    let url = format!("{}/payments/service-health", endpoint);

    let res = client.get(&url).send().await;

    match res {
        Ok(resp) => {
            if resp.status() == 200 {
                let js = resp.json::<HealthCheck>().await.unwrap();
                HealthCheck {
                    failing: js.failing,
                    min_response_time: js.min_response_time,
                }
            } else {
                HealthCheck {
                    failing: true,
                    min_response_time: 0,
                }
            }
        }
        Err(_) => HealthCheck {
            failing: true,
            min_response_time: 0,
        },
    }
}
