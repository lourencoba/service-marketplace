pub mod health;
pub mod users;

use axum::{
    routing::{get, post},
    Router,
};
use crate::state::AppState;
use health::healthcheck;
use users::{create_user, list_users};

pub fn create_router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(healthcheck))
        .route("/users", get(list_users).post(create_user))
        .with_state(state)
}
