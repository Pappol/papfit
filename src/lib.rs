mod ai;
pub mod api;
pub mod backup;
pub mod db;
mod diet;
mod error;
mod example;
mod foods;
mod headers;
mod origin;
mod patterns;
pub mod push;
pub mod reminders;
mod repeats;
mod report;
mod shopping;
mod sleep;
mod standard_diet;
mod standard_training;
mod swaps;
mod training;
pub mod web;
mod weight;

use std::path::PathBuf;

use axum::{Router, middleware};
pub use example::Example;
use sqlx::SqlitePool;
use tower_http::trace::TraceLayer;

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub backup_dir: PathBuf,
    pub example: Example,
}

pub fn app(state: AppState) -> Router {
    let example = state.example.clone();
    api::router(state)
        .fallback(web::serve)
        .layer(middleware::from_fn_with_state(
            example,
            example::choose_data,
        ))
        .layer(middleware::from_fn(origin::refuse_other_sites))
        .layer(middleware::from_fn(headers::protect))
        .layer(TraceLayer::new_for_http())
}
