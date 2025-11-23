mod db;
mod state;
mod routes;
mod models;
mod services;

use crate::db::create_pool;
use crate::routes::create_router;
use crate::state::AppState;
use std::net::SocketAddr;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
  // carrega .env se existir
  dotenvy::dotenv().ok();

  let database_url =
    std::env::var("DATABASE_URL").expect("DATABASE_URL não definida");

  let pool = create_pool(&database_url).await?;

  let state = AppState::new(pool);

  let app = create_router(state);

  let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
  println!("listening on {}", addr);

  let listener = TcpListener::bind(addr).await?;
  axum::serve(listener, app).await?;

  Ok(())
}
