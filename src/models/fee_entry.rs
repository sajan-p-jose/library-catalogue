use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use chrono::NaiveDate;

#[derive(Serialize, Deserialize, FromRow, Debug, Clone)]
pub struct FeeEntry {
    pub id: Uuid,
    pub student_id: Uuid,
    pub fee_type_id: Uuid,
    pub amount_paid: f64,
    pub payment_date: NaiveDate,
    pub receipt_number: String,
    pub notes: Option<String>,
    pub created_at: chrono::NaiveDateTime,
    pub updated_at: chrono::NaiveDateTime,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct CreateFeeEntryRequest {
    pub student_id: Uuid,
    pub fee_type_id: Uuid,
    pub amount_paid: f64,
    pub payment_date: NaiveDate,
    pub receipt_number: String,
    pub notes: Option<String>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct UpdateFeeEntryRequest {
    pub amount_paid: Option<f64>,
    pub payment_date: Option<NaiveDate>,
    pub receipt_number: Option<String>,
    pub notes: Option<String>,
}