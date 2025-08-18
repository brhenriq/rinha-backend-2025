use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct SendPayment {
    pub correlation_id: String,
    pub amount: f64,
    pub requested_at: String,
}

#[derive(Deserialize, Serialize, Debug)]
pub struct HealthCheck {
    pub failing: bool,
    #[serde(rename = "minResponseTime")]
    pub min_response_time: i32,
}

#[derive(Deserialize, Serialize, Debug)]
pub struct HealthCheckStatus {
    pub failing: bool,
    pub min_response_time: i32,
    pub timestamp: i64,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct Endpoint {
    pub url: String,
    pub processor: String,
}

#[derive(Deserialize, Serialize)]
pub struct ResponseStatus {
    status: String,
}

#[derive(Deserialize, Serialize, Debug)]
pub struct Payment {
    pub correlation_id: String,
    pub amount: f64,
}

#[derive(Deserialize, Serialize, Debug)]
pub struct PaymentRequest {
    pub correlationId: String,
    pub amount: f64,
}

#[derive(Serialize)]
pub struct Healthcheck {
    pub healthcheck: String,
}

#[derive(Debug, Deserialize)]
pub struct PaymentQueryParams {
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSummary {
    pub processor: String,
    pub total_req: i32,
    pub amount: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Info {
    pub error: bool,
    pub message: String,
}
