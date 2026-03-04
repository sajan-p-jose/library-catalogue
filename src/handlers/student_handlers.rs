use actix_web::{web, HttpResponse, Result};
use serde_json::json;
use uuid::Uuid;
use crate::models::{Student, CreateStudentRequest, UpdateStudentRequest};
use sqlx::PgPool;

#[actix_web::get("/students")]
pub async fn get_students(db: web::Data<PgPool>) -> Result<HttpResponse> {
    match sqlx::query_as::<_, Student>(
        "SELECT * FROM students ORDER BY created_at DESC"
    )
    .fetch_all(db.get_ref())
    .await {
        Ok(students) => Ok(HttpResponse::Ok().json(students)),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"error": e.to_string()}))),
    }
}

#[actix_web::post("/students")]
pub async fn create_student(
    db: web::Data<PgPool>,
    student_data: web::Json<CreateStudentRequest>,
) -> Result<HttpResponse> {
    let student = student_data.into_inner();
    
    match sqlx::query_as::<_, Student>(
        r#"
        INSERT INTO students (
            id, admission_number, first_name, last_name, date_of_birth, 
            class, section, email, phone, address, created_at, updated_at
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, NOW(), NOW())
        RETURNING *
        "#
    )
    .bind(Uuid::new_v4())
    .bind(student.admission_number)
    .bind(student.first_name)
    .bind(student.last_name)
    .bind(student.date_of_birth)
    .bind(student.class)
    .bind(student.section)
    .bind(student.email)
    .bind(student.phone)
    .bind(student.address)
    .fetch_one(db.get_ref())
    .await {
        Ok(student) => Ok(HttpResponse::Ok().json(student)),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"error": e.to_string()}))),
    }
}

#[actix_web::get("/students/{id}")]
pub async fn get_student_by_id(db: web::Data<PgPool>, id: web::Path<Uuid>) -> Result<HttpResponse> {
    match sqlx::query_as::<_, Student>("SELECT * FROM students WHERE id = $1")
        .bind(id.into_inner())
        .fetch_one(db.get_ref())
        .await {
            Ok(student) => Ok(HttpResponse::Ok().json(student)),
            Err(_) => Ok(HttpResponse::NotFound().json(json!({"error": "Student not found"}))),
        }
}

#[actix_web::put("/students/{id}")]
pub async fn update_student(
    db: web::Data<PgPool>,
    id: web::Path<Uuid>,
    student_data: web::Json<UpdateStudentRequest>,
) -> Result<HttpResponse> {
    let student = student_data.into_inner();
    let student_id = id.into_inner();

    // Check if student exists
    match sqlx::query_as::<_, Student>("SELECT * FROM students WHERE id = $1")
        .bind(student_id)
        .fetch_one(db.get_ref())
        .await {
            Ok(_) => {},
            Err(_) => return Ok(HttpResponse::NotFound().json(json!({"error": "Student not found"}))),
        }

    // Build dynamic update query
    let mut query = String::from("UPDATE students SET updated_at = NOW()");
    let mut params = vec![student_id];
    let mut param_index = 2;

    if let Some(first_name) = &student.first_name {
        query.push_str(&format!(", first_name = ${}", param_index));
        params.push(first_name.as_str());
        param_index += 1;
    }
    if let Some(last_name) = &student.last_name {
        query.push_str(&format!(", last_name = ${}", param_index));
        params.push(last_name.as_str());
        param_index += 1;
    }
    if let Some(date_of_birth) = student.date_of_birth {
        query.push_str(&format!(", date_of_birth = ${}", param_index));
        params.push(date_of_birth);
        param_index += 1;
    }
    if let Some(class) = &student.class {
        query.push_str(&format!(", class = ${}", param_index));
        params.push(class.as_str());
        param_index += 1;
    }
    if let Some(section) = &student.section {
        query.push_str(&format!(", section = ${}", param_index));
        params.push(section.as_ref());
        param_index += 1;
    }
    if let Some(email) = &student.email {
        query.push_str(&format!(", email = ${}", param_index));
        params.push(email.as_ref());
        param_index += 1;
    }
    if let Some(phone) = &student.phone {
        query.push_str(&format!(", phone = ${}", param_index));
        params.push(phone.as_ref());
        param_index += 1;
    }
    if let Some(address) = &student.address {
        query.push_str(&format!(", address = ${}", param_index));
        params.push(address.as_ref());
        param_index += 1;
    }

    query.push_str(" WHERE id = $1 RETURNING *");

    // Convert params to proper types for sqlx
    let result = sqlx::query_as::<_, Student>(&query)
        .bind(student_id)
        .bind_opt(student.first_name.as_deref())
        .bind_opt(student.last_name.as_deref())
        .bind_opt(student.date_of_birth)
        .bind_opt(student.class.as_deref())
        .bind_opt(student.section.as_deref())
        .bind_opt(student.email.as_deref())
        .bind_opt(student.phone.as_deref())
        .bind_opt(student.address.as_deref())
        .fetch_one(db.get_ref())
        .await;

    match result {
        Ok(updated_student) => Ok(HttpResponse::Ok().json(updated_student)),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"error": e.to_string()}))),
    }
}

#[actix_web::delete("/students/{id}")]
pub async fn delete_student(db: web::Data<PgPool>, id: web::Path<Uuid>) -> Result<HttpResponse> {
    match sqlx::query("DELETE FROM students WHERE id = $1")
        .bind(id.into_inner())
        .execute(db.get_ref())
        .await {
            Ok(result) => {
                if result.rows_affected() == 0 {
                    Ok(HttpResponse::NotFound().json(json!({"error": "Student not found"})))
                } else {
                    Ok(HttpResponse::Ok().json(json!({"message": "Student deleted successfully"})))
                }
            },
            Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"error": e.to_string()}))),
        }
}