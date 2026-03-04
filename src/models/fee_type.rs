use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Serialize, Deserialize, FromRow, Debug, Clone)]
pub struct FeeType {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub amount: f64,
    pub created_at: chrono::NaiveDateTime,
    pub updated_at: chrono::NaiveDateTime,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct CreateFeeTypeRequest {
    pub name: String,
    pub description: Option<String>,
    pub amount: f64,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct UpdateFeeTypeRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub amount: Option<f64>,
}