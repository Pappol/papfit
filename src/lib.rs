mod ai;
pub mod api;
pub mod backup;
pub mod db;
mod diet;
mod error;
mod origin;
pub mod push;
pub mod reminders;
mod report;
mod sleep;
mod standard_diet;
mod standard_training;
mod training;
pub mod web;
mod weight;

use std::path::PathBuf;

use axum::{Router, middleware};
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
        .layer(middleware::from_fn(origin::refuse_other_sites))
        .layer(TraceLayer::new_for_http())
}
