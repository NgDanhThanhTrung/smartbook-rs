pub mod api;
pub mod db;

use std::sync::{Arc, Mutex};
use axum::{
    extract::Request,
    http::header,
    middleware::{self, Next},
    response::Response,
    Router,
};
use rusqlite::Connection;
use tower_http::services::ServeDir;

pub struct AppState {
    pub db: Mutex<Connection>,
}

// Tránh browser cache file tĩnh cũ (đặc biệt sau khi refactor modules)
async fn no_cache_static(req: Request, next: Next) -> Response {
    let path = req.uri().path().to_string();
    let mut res = next.run(req).await;
    if path.starts_with("/js/") || path.ends_with(".css") || path.ends_with(".html") || path == "/" {
        res.headers_mut()
            .insert(header::CACHE_CONTROL, header::HeaderValue::from_static("no-cache"));
    }
    res
}

pub fn create_app(state: Arc<AppState>) -> Router {
    Router::new()
        .merge(api::routes())
        .fallback_service(ServeDir::new("public"))
        .layer(middleware::from_fn(no_cache_static))
        .with_state(state)
}
