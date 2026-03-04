use actix_web::{web, HttpResponse, Result};
use serde_json::json;
use uuid::Uuid;
use crate::models::{FeeType, CreateFeeTypeRequest, UpdateFeeTypeRequest};
use sqlx::PgPool;

#[actix_web::get("/fee-types")]
pub async fn get_fee_types(db: web::Data<PgPool>) -> Result<HttpResponse> {
    match sqlx::query_as::<_, FeeType>(
        "SELECT * FROM fee_types ORDER BY created_at DESC"
    )
    .fetch_all(db.get_ref())
    .await {
        Ok(fee_types) => Ok(HttpResponse::Ok().json(fee_types)),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"error": e.to_string()}))),
    }
}

#[actix_web::post("/fee-types")]
pub async fn create_fee_type(
    db: web::Data<PgPool>,
    fee_type_data: web::Json<CreateFeeTypeRequest>,
) -> Result<HttpResponse> {
    let fee_type = fee_type_data.into_inner();
    
    match sqlx::query_as::<_, FeeType>(
        r#"
        INSERT INTO fee_types (
            id, name, description, amount, created_at, updated_at
        )
        VALUES ($1, $2, $3, $4, NOW(), NOW())
        RETURNING *
        "#
    )
    .bind(Uuid::new_v4())
    .bind(fee_type.name)
    .bind(fee_type.description)
    .bind(fee_type.amount)
    .fetch_one(db.get_ref())
    .await {
        Ok(fee_type) => Ok(HttpResponse::Ok().json(fee_type)),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"error": e.to_string()}))),
    }
}

#[actix_web::get("/fee-types/{id}")]
pub async fn get_fee_type_by_id(db: web::Data<PgPool>, id: web::Path<Uuid>) -> Result<HttpResponse> {
    match sqlx::query_as::<_, FeeType>("SELECT * FROM fee_types WHERE id = $1")
        .bind(id.into_inner())
        .fetch_one(db.get_ref())
        .await {
            Ok(fee_type) => Ok(HttpResponse::Ok().json(fee_type)),
            Err(_) => Ok(HttpResponse::NotFound().json(json!({"error": "Fee type not found"}))),
        }
}

#[actix_web::put("/fee-types/{id}")]
pub async fn update_fee_type(
    db: web::Data<PgPool>,
    id: web::Path<Uuid>,
    fee_type_data: web::Json<UpdateFeeTypeRequest>,
) -> Result<HttpResponse> {
    let fee_type = fee_type_data.into_inner();
    let fee_type_id = id.into_inner();

    // Check if fee type exists
    match sqlx::query_as::<_, FeeType>("SELECT * FROM fee_types WHERE id = $1")
        .bind(fee_type_id)
        .fetch_one(db.get_ref())
        .await {
            Ok(_) => {},
            Err(_) => return Ok(HttpResponse::NotFound().json(json!({"error": "Fee type not found"}))),
        }

    // Build dynamic update query
    let mut query = String::from("UPDATE fee_types SET updated_at = NOW()");
    let mut params = vec![fee_type_id];
    let mut param_index = 2;

    if let Some(name) = &fee_type.name {
        query.push_str(&format!(", name = ${}", param_index));
        params.push(name.as_str());
        param_index += 1;
    }
    if let Some(description) = &fee_type.description {
        query.push_str(&format!(", description = ${}", param_index));
        params.push(description.as_ref());
        param_index += 1;
    }
    if let Some(amount) = fee_type.amount {
        query.push_str(&format!(", amount = ${}", param_index));
        params.push(amount);
        param_index += 1;
    }

    query.push_str(" WHERE id = $1 RETURNING *");

    // Convert params to proper types for sqlx
    let result = sqlx::query_as::<_, FeeType>(&query)
        .bind(fee_type_id)
        .bind_opt(fee_type.name.as_deref())
        .bind_opt(fee_type.description.as_deref())
        .bind_opt(fee_type.amount)
        .fetch_one(db.get_ref())
        .await;

    match result {
        Ok(updated_fee_type) => Ok(HttpResponse::Ok().json(updated_fee_type)),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"error": e.to_string()}))),
    }
}

#[actix_web::delete("/fee-types/{id}")]
pub async fn delete_fee_type(db: web::Data<PgPool>, id: web::Path<Uuid>) -> Result<HttpResponse> {
    match sqlx::query("DELETE FROM fee_types WHERE id = $1")
        .bind(id.into_inner())
        .execute(db.get_ref())
        .await {
            Ok(result) => {
                if result.rows_affected() == 0 {
                    Ok(HttpResponse::NotFound().json(json!({"error": "Fee type not found"})))
                } else {
                    Ok(HttpResponse::Ok().json(json!({"message": "Fee type deleted successfully"})))
                }
            },
            Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"error": e.to_string()}))),
        }
}