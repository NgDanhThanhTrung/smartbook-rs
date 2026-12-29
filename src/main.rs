use smartbookcabinet::{create_app, db, AppState};
use std::sync::{Arc, Mutex};

#[tokio::main]
async fn main() {
    let db_path = std::env::var("DATABASE_PATH").unwrap_or_else(|_| "smartbook.db".into());
    let conn = db::init(&db_path).expect("không mở được database");
    let state = Arc::new(AppState {
        db: Mutex::new(conn),
    });
    let app = create_app(state);
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port))
        .await
        .expect("không bind được cổng");
    println!("Smart Book Cabinet: http://0.0.0.0:{port}");
    axum::serve(listener, app).await.unwrap();
}
