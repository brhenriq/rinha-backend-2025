use crate::models::PaymentSummary;
use chrono::{DateTime, Utc};
use sqlx::{Error, Row, postgres::PgRow, query};

pub async fn save_payment(
    correlation_id: &String,
    value: &f64,
    requested_at: &String,
    processor: &String,
) {
    let _response = query(
        r#"
            INSERT INTO payments(correlation_id, value, requested_at, processed, processor)
            VALUES($1::uuid, $2, $3::timestamp, true, $4);
        "#,
    )
    .bind(correlation_id.clone())
    .bind(value.clone())
    .bind(requested_at.clone())
    .bind(processor.clone());

    match _response
        .execute(crate::database::DATABASE_POOL.get().await)
        .await
    {
        Err(e) => error!("ERROR INSERTING PAYMENT {:?}", e),
        Ok(_) => (),
    }
}

pub async fn get_summary(
    start_date: Option<DateTime<Utc>>,
    end_date: Option<DateTime<Utc>>,
) -> Vec<PaymentSummary> {
    let mut sql = String::from(
        "SELECT p.processor, COUNT(p.id)::int AS total_req, SUM(p.value)::float AS amount FROM payments p WHERE p.processor IS NOT NULL AND p.processed IS TRUE",
    );

    if start_date.is_some() {
        sql.push_str(" AND requested_at >= $1");
    }
    if end_date.is_some() {
        sql.push_str(" AND requested_at <= $2");
    }

    sql.push_str(" GROUP BY p.processor");

    let mut q = query(&sql);

    if let Some(start) = start_date {
        q = q.bind(start);
    }
    if let Some(end) = end_date {
        q = q.bind(end);
    }

    let result: Result<Vec<PaymentSummary>, Error> = q
        .map(|row: PgRow| PaymentSummary {
            processor: row.get("processor"),
            amount: row.get("amount"),
            total_req: row.get("total_req"),
        })
        .fetch_all(crate::database::DATABASE_POOL.get().await)
        .await;

    match result {
        Ok(res) => res,
        Err(_) => {
            error!("ERROR ON GET SUMMARY");
            [].to_vec()
        }
    }
}

pub async fn purge_payments() {
    let _response = query(
        r#"
            TRUNCATE payments;
        "#,
    );

    match _response
        .execute(crate::database::DATABASE_POOL.get().await)
        .await
    {
        Err(e) => error!("ERROR RESETING PAYMENTS {:?}", e),
        Ok(_) => (),
    }
}
