use sqlx::PgPool;

use crate::models::user::{CreateUser, User};

pub async fn create_user(
    pool: &PgPool,
    data: CreateUser,
) -> Result<User, sqlx::Error> {
    sqlx::query_as::<_, User>(
        r#"
        INSERT INTO users (name, email)
        VALUES ($1, $2)
        RETURNING id, name, email
        "#,
    )
    .bind(&data.name)
    .bind(&data.email)
    .fetch_one(pool)
    .await
}

pub async fn list_users(pool: &PgPool) -> Result<Vec<User>, sqlx::Error> {
    sqlx::query_as::<_, User>(
        r#"
        SELECT id, full_name, email
        FROM users
        ORDER BY id
        "#,
    )
    .fetch_all(pool)
    .await
}
