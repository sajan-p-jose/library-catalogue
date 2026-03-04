use actix_web::web;

pub fn config_services(cfg: &mut web::ServiceConfig) {
    cfg
        .service(get_students)
        .service(create_student)
        .service(get_student_by_id)
        .service(update_student)
        .service(delete_student)
        
        .service(get_fee_types)
        .service(create_fee_type)
        .service(get_fee_type_by_id)
        .service(update_fee_type)
        .service(delete_fee_type)
        
        .service(get_fee_entries)
        .service(create_fee_entry)
        .service(get_fee_entry_by_id)
        .service(update_fee_entry)
        .service(delete_fee_entry);
}

// Import all handler functions
mod student_handlers;
mod fee_type_handlers;
mod fee_entry_handlers;

// Re-export the handler functions
pub use student_handlers::*;
pub use fee_type_handlers::*;
pub use fee_entry_handlers::*;