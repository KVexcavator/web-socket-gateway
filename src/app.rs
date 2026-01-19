use axum::Router;
use crate::{routes, state::AppState};

pub fn build_app(state: AppState) -> Router {
    routes::router(state)
}