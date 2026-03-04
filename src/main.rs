use actix_web::{web, App, HttpServer, middleware::Logger};
use dotenv::dotenv;
use std::env;

mod models;
mod handlers;
mod database;
mod utils;
use actix_files;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();
    env_logger::init();

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let pool = database::establish_connection(&database_url).await;

    // Run migrations
    sqlx::migrate!("./migrations").run(&pool).await.unwrap();

    let server_port = env::var("SERVER_PORT").unwrap_or_else(|_| "8080".to_string()).parse().unwrap();

    println!("Starting server on port {}", server_port);

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .configure(handlers::config_services)
            .service(actix_files::Files::new("/", "./static/").index_file("index.html"))
            .wrap(Logger::default())
    })
    .bind(("127.0.0.1", server_port))?
    .run()
    .await
}