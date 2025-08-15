// src/core_services/user_management.rs

use crate::{database::db_connection::DbPool, models::user::User};
use sqlx::{Error, PgConnection};

// Functions for user management
pub async fn create_user(
    conn: &mut PgConnection,
    username: &str,
    email: &str,
) -> Result<User, Error> {
    let user = sqlx::query_as!(
        User,
        "INSERT INTO users (username, email) VALUES ($1, $2) RETURNING id, username, email",
        username,
        email
    )
    .fetch_one(conn)
    .await?;

    Ok(user)
}

pub async fn get_user(pool: &DbPool, id: u64) -> Option<User> {
    // Logic to retrieve a user by ID
    None
}
