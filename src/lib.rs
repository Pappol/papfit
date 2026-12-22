pub mod api;
pub mod backup;
pub mod db;
pub mod web;

use std::path::PathBuf;

use axum::Router;
use sqlx::SqlitePool;
use tower_http::trace::TraceLayer;

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub backup_dir: PathBuf,
}

pub fn app(state: AppState) -> Router {
    api::router(state)
        .fallback(web::serve)
        .layer(TraceLayer::new_for_http())
}
