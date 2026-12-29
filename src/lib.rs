pub mod api;
pub mod db;

use std::sync::{Arc, Mutex};
use axum::Router;
use rusqlite::Connection;
use tower_http::services::ServeDir;

pub struct AppState {
    pub db: Mutex<Connection>,
}

pub fn create_app(state: Arc<AppState>) -> Router {
    Router::new()
        .merge(api::routes())
        .fallback_service(ServeDir::new("public"))
        .with_state(state)
}
