// src/main.rs

mod api;
mod core_services;
mod database;
mod models;

use actix_web::{get, App, HttpResponse, HttpServer, Responder};
use api::user_handler;
use database::db_connection::{self, DbPool};

#[get("/health")]
async fn health() -> impl Responder {
    HttpResponse::Ok().body("OK")
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let pool: DbPool = db_connection::establish_connection().await;

    HttpServer::new(move || {
        App::new()
            .app_data(actix_web::web::Data::new(pool.clone()))
            .service(health)
            .configure(user_handler::config)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
