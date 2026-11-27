use crate::state::AppState;

mod handlers;
mod models;
mod routes;
mod state;
#[tokio::main]
async fn main() {
    // app state
    let app_state = AppState::new();

    // routes
    let app = routes::get_router(app_state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:9999").await.unwrap();
    // tcp connection
    // run

    axum::serve(listener, app).await.unwrap();
}
