use actix_web::{web, HttpResponse, Result};
use serde_json::json;
use uuid::Uuid;
use crate::models::{FeeEntry, CreateFeeEntryRequest, UpdateFeeEntryRequest};
use sqlx::PgPool;

#[actix_web::get("/fee-entries")]
pub async fn get_fee_entries(db: web::Data<PgPool>) -> Result<HttpResponse> {
    match sqlx::query_as::<_, FeeEntry>(
        "SELECT * FROM fee_entries ORDER BY created_at DESC"
    )
    .fetch_all(db.get_ref())
    .await {
        Ok(fee_entries) => Ok(HttpResponse::Ok().json(fee_entries)),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"error": e.to_string()}))),
    }
}

#[actix_web::post("/fee-entries")]
pub async fn create_fee_entry(
    db: web::Data<PgPool>,
    fee_entry_data: web::Json<CreateFeeEntryRequest>,
) -> Result<HttpResponse> {
    let fee_entry = fee_entry_data.into_inner();
    
    match sqlx::query_as::<_, FeeEntry>(
        r#"
        INSERT INTO fee_entries (
            id, student_id, fee_type_id, amount_paid, payment_date, 
            receipt_number, notes, created_at, updated_at
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, NOW(), NOW())
        RETURNING *
        "#
    )
    .bind(Uuid::new_v4())
    .bind(fee_entry.student_id)
    .bind(fee_entry.fee_type_id)
    .bind(fee_entry.amount_paid)
    .bind(fee_entry.payment_date)
    .bind(fee_entry.receipt_number)
    .bind(fee_entry.notes)
    .fetch_one(db.get_ref())
    .await {
        Ok(fee_entry) => Ok(HttpResponse::Ok().json(fee_entry)),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"error": e.to_string()}))),
    }
}

#[actix_web::get("/fee-entries/{id}")]
pub async fn get_fee_entry_by_id(db: web::Data<PgPool>, id: web::Path<Uuid>) -> Result<HttpResponse> {
    match sqlx::query_as::<_, FeeEntry>("SELECT * FROM fee_entries WHERE id = $1")
        .bind(id.into_inner())
        .fetch_one(db.get_ref())
        .await {
            Ok(fee_entry) => Ok(HttpResponse::Ok().json(fee_entry)),
            Err(_) => Ok(HttpResponse::NotFound().json(json!({"error": "Fee entry not found"}))),
        }
}

#[actix_web::put("/fee-entries/{id}")]
pub async fn update_fee_entry(
    db: web::Data<PgPool>,
    id: web::Path<Uuid>,
    fee_entry_data: web::Json<UpdateFeeEntryRequest>,
) -> Result<HttpResponse> {
    let fee_entry = fee_entry_data.into_inner();
    let fee_entry_id = id.into_inner();

    // Check if fee entry exists
    match sqlx::query_as::<_, FeeEntry>("SELECT * FROM fee_entries WHERE id = $1")
        .bind(fee_entry_id)
        .fetch_one(db.get_ref())
        .await {
            Ok(_) => {},
            Err(_) => return Ok(HttpResponse::NotFound().json(json!({"error": "Fee entry not found"}))),
        }

    // Build dynamic update query
    let mut query = String::from("UPDATE fee_entries SET updated_at = NOW()");
    let mut params = vec![fee_entry_id];
    let mut param_index = 2;

    if let Some(amount_paid) = fee_entry.amount_paid {
        query.push_str(&format!(", amount_paid = ${}", param_index));
        params.push(amount_paid);
        param_index += 1;
    }
    if let Some(payment_date) = fee_entry.payment_date {
        query.push_str(&format!(", payment_date = ${}", param_index));
        params.push(payment_date);
        param_index += 1;
    }
    if let Some(receipt_number) = &fee_entry.receipt_number {
        query.push_str(&format!(", receipt_number = ${}", param_index));
        params.push(receipt_number.as_str());
        param_index += 1;
    }
    if let Some(notes) = &fee_entry.notes {
        query.push_str(&format!(", notes = ${}", param_index));
        params.push(notes.as_ref());
        param_index += 1;
    }

    query.push_str(" WHERE id = $1 RETURNING *");

    // Convert params to proper types for sqlx
    let result = sqlx::query_as::<_, FeeEntry>(&query)
        .bind(fee_entry_id)
        .bind_opt(fee_entry.amount_paid)
        .bind_opt(fee_entry.payment_date)
        .bind_opt(fee_entry.receipt_number.as_deref())
        .bind_opt(fee_entry.notes.as_deref())
        .fetch_one(db.get_ref())
        .await;

    match result {
        Ok(updated_fee_entry) => Ok(HttpResponse::Ok().json(updated_fee_entry)),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"error": e.to_string()}))),
    }
}

#[actix_web::delete("/fee-entries/{id}")]
pub async fn delete_fee_entry(db: web::Data<PgPool>, id: web::Path<Uuid>) -> Result<HttpResponse> {
    match sqlx::query("DELETE FROM fee_entries WHERE id = $1")
        .bind(id.into_inner())
        .execute(db.get_ref())
        .await {
            Ok(result) => {
                if result.rows_affected() == 0 {
                    Ok(HttpResponse::NotFound().json(json!({"error": "Fee entry not found"})))
                } else {
                    Ok(HttpResponse::Ok().json(json!({"message": "Fee entry deleted successfully"})))
                }
            },
            Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"error": e.to_string()}))),
        }
}