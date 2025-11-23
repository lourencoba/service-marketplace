use sqlx::PgPool;

pub async fn create_pool(database_url: &str) -> anyhow::Result<PgPool> {
    let pool = PgPool::connect(database_url).await?;

    // roda todas as migrations pendentes
    sqlx::migrate!("./migrations").run(&pool).await?;

    Ok(pool)
}
