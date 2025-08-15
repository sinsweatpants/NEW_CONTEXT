// src/api/user_handler.rs

use crate::{
    core_services::user_management,
    database::db_connection::DbPool,
    models::user::{User, UserRequest},
};
use actix_web::{post, web, HttpResponse, Responder};

#[post("/register")]
async fn register_user(
    pool: web::Data<DbPool>,
    user_req: web::Json<UserRequest>,
) -> impl Responder {
    let mut conn = pool.acquire().await.unwrap();
    let user = user_management::create_user(&mut conn, &user_req.username, &user_req.email).await;

    match user {
        Ok(user) => HttpResponse::Ok().json(user),
        Err(_) => HttpResponse::InternalServerError().finish(),
    }
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(register_user);
}
