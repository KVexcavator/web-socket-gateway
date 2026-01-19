pub mod root;
pub mod health;
pub mod ws;
use axum::{routing::get, Router};
use crate::state::AppState;

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/", get(root::root))
        .route("/health", get(health::health))
        .route("/ws", get(ws::ws_handler))
        .with_state(state)
}