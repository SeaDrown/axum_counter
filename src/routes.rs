use axum::{
    Router,
    routing::{get, patch, put},
};

use crate::handlers::counter;
use crate::state::AppState;

pub fn get_router(app_state: AppState) -> Router {
    Router::new()
        .route("/", get(root))
        .route("/health", get(health))
        .route("/count", get(counter::count))
        .route("/increment", patch(counter::increment))
        .route("/reset", put(counter::reset))
        .with_state(app_state)
}

pub async fn root() -> &'static str {
    "root"
}

pub async fn health() -> &'static str {
    "O.K"
}
