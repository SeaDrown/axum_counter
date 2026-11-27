use crate::state::AppState;

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};

pub async fn count(State(app_state): State<AppState>) -> Json<isize> {
    let counter = app_state.counter.lock().unwrap();

    Json(*counter)
}

pub async fn increment() {}

pub async fn deincrement() {}

pub async fn reset() {}
