use crate::models::{Healthcheck, PaymentQueryParams, PaymentRequest, PaymentSummary};
use crate::produce_event;
use crate::shared::db::get_summary;
use crate::shared::db::purge_payments;
use actix_web::HttpResponse;
use actix_web::{Responder, Result, get, post, web, web::Json};
use serde_json::json;
use tokio::sync::mpsc::UnboundedSender;

#[post("/payments")]
async fn payments(
    Json(_props): Json<PaymentRequest>,
    sender: web::Data<UnboundedSender<PaymentRequest>>,
) -> impl Responder {
    let _ = produce_event(&sender, _props);

    HttpResponse::Ok()
}

#[post("/purge-payments")]
async fn purge() -> impl Responder {
    purge_payments().await;
    HttpResponse::Ok()
}

#[get("/payments-summary")]
async fn summary(query: web::Query<PaymentQueryParams>) -> Result<impl Responder> {
    let start = query.from;
    let end = query.to;

    let summ = get_summary(start, end).await;

    let default_processor = summ
        .iter()
        .find(|p| p.processor.eq_ignore_ascii_case("default"));
    let fallback = summ
        .iter()
        .find(|p| p.processor.eq_ignore_ascii_case("fallback"));

    let default_sum = match default_processor {
        None => PaymentSummary {
            processor: "".to_string(),
            total_req: 0,
            amount: 0.00,
        },
        Some(sum) => PaymentSummary {
            processor: "".to_string(),
            total_req: sum.total_req,
            amount: sum.amount,
        },
    };

    let fallback_sum = match fallback {
        None => PaymentSummary {
            processor: "".to_string(),
            total_req: 0,
            amount: 0.00,
        },
        Some(sum) => PaymentSummary {
            processor: "".to_string(),
            total_req: sum.total_req,
            amount: sum.amount,
        },
    };

    Ok(web::Json(json!({
        "default" : {
            "totalRequests": default_sum.total_req,
            "totalAmount": default_sum.amount
        },
        "fallback" : {
            "totalRequests": fallback_sum.total_req,
            "totalAmount": fallback_sum.amount
        }
    })))
}

#[get("/healthcheck")]
async fn healthcheck() -> Result<impl Responder> {
    let obj = Healthcheck {
        healthcheck: "server is alive".to_string(),
    };
    Ok(web::Json(obj))
}
