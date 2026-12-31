mod configs;
mod db;
mod errors;
mod handlers;
mod models;

use axum::{
    Json, Router,
    routing::{get, post},
};
use serde_json::json;

use tower_http::cors::CorsLayer;
use tracing_subscriber;

use crate::{
    configs::Config,
    db::create_pool,
    handlers::notes::{create_note, delete_note, get_note, list_notes, update_note},
};

async fn health_check() -> Json<serde_json::Value> {
    Json(json!({
        "status": "ok",
        "service": "rust-api-learn",
        "version": "0.1.0"
    }))
}

#[derive(Clone)]
pub struct AppState {
    pub db: sqlx::MySqlPool,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let config = Config::from_env();
    let pool = create_pool(&config.database_url)
        .await
        .expect("Failed to connect to db");

    let state = AppState { db: pool };

    let app = Router::new()
        .route("/", get(health_check))
        .route("/notes", post(create_note).get(list_notes))
        .route(
            "/notes/{id}",
            get(get_note).put(update_note).delete(delete_note),
        )
        .layer(CorsLayer::permissive()) // allow all - dev only
        .with_state(state);

    let addr = format!("{}:{}", config.host, config.port);
    tracing::info!("Listening on {}", addr);

    let listner = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listner, app).await.unwrap();
}
