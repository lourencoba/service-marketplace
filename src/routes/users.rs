use axum::{
    extract::State,
    http::StatusCode,
    Json,
};

use crate::{
    models::user::{CreateUser, User},
    services::user_service,
    state::AppState,
};

pub async fn create_user(
    State(state): State<AppState>,
    Json(payload): Json<CreateUser>,
) -> Result<Json<User>, StatusCode> {
    match user_service::create_user(&state.db, payload).await {
        Ok(user) => Ok(Json(user)),
        Err(e) => {
            eprintln!("Erro ao criar usuário: {:?}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn list_users(
    State(state): State<AppState>,
) -> Result<Json<Vec<User>>, StatusCode> {
    match user_service::list_users(&state.db).await {
        Ok(users) => Ok(Json(users)),
        Err(e) => {
            eprintln!("Erro ao listar usuários: {:?}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}
