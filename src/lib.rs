mod ai;
mod api;
pub mod backup;
mod dates;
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
mod settings;
mod shopping;
mod sleep;
mod standard_diet;
mod standard_training;
mod swaps;
mod training;
mod web;
mod weight;

use std::path::PathBuf;

use axum::{Router, middleware};
pub use example::Example;
use sqlx::SqlitePool;
use tower_http::{
    compression::{
        CompressionLayer, Predicate,
        predicate::{DefaultPredicate, NotForContentType},
    },
    trace::TraceLayer,
};

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub backup_dir: PathBuf,
    pub example: Example,
}

/// Sends everything compressed, except for images and fonts, which already are.
pub fn app(state: AppState) -> Router {
    let example = state.example.clone();
    let compressible = DefaultPredicate::new().and(NotForContentType::const_new("font/"));
    api::router(state)
        .fallback(web::serve)
        .layer(middleware::from_fn_with_state(
            example,
            example::choose_data,
        ))
        .layer(middleware::from_fn(origin::refuse_other_sites))
        .layer(middleware::from_fn(headers::protect))
        .layer(CompressionLayer::new().compress_when(compressible))
        .layer(TraceLayer::new_for_http())
}
