use axum::{Json, Router, extract::State, http::StatusCode, routing::get};
use jiff::Timestamp;
use serde::Serialize;
use utoipa::{OpenApi, ToSchema};
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    AppState, ai, backup, diet, example, foods, patterns, reminders, report, shopping, sleep,
    swaps, training, weight,
};

#[derive(OpenApi)]
#[openapi(info(
    title = "Papfit",
    description = "Diet, weight, exercise and sleep tracker"
))]
struct ApiDoc;

pub fn router(state: AppState) -> Router {
    let (router, openapi) = OpenApiRouter::with_openapi(ApiDoc::openapi())
        .nest(
            "/api/v1",
            OpenApiRouter::new()
                .routes(routes!(health))
                .merge(weight::router())
                .merge(diet::router())
                .merge(foods::router())
                .merge(swaps::router())
                .merge(shopping::router())
                .merge(training::router())
                .merge(sleep::router())
                .merge(report::router())
                .merge(patterns::router())
                .merge(ai::router())
                .merge(reminders::router())
                .merge(example::router()),
        )
        .with_state(state)
        .split_for_parts();
    router.route(
        "/api/openapi.json",
        get(move || async move { Json(openapi) }),
    )
}

#[derive(Serialize, ToSchema)]
struct Health {
    /// Whether the server can read its database.
    healthy: bool,
    version: &'static str,
    #[schema(value_type = Option<String>, format = DateTime)]
    last_backup_at: Option<Timestamp>,
    /// True when the newest backup is more than two days old, or there is none.
    backup_overdue: bool,
}

/// Report whether the server works and when it was last backed up.
///
/// An overdue backup does not make the server unhealthy, because restarting would not help.
#[utoipa::path(
    get,
    path = "/health",
    responses((status = 200, body = Health), (status = 503, body = Health))
)]
async fn health(State(state): State<AppState>) -> (StatusCode, Json<Health>) {
    let database = sqlx::query("SELECT count(*) FROM sqlite_master")
        .execute(&state.pool)
        .await;
    if let Err(error) = &database {
        tracing::error!("cannot read the database: {error}");
    }
    let backups = backup::list(&state.backup_dir).unwrap_or_else(|error| {
        tracing::error!("cannot list backups: {error:#}");
        Vec::new()
    });
    let status = match database {
        Ok(_) => StatusCode::OK,
        Err(_) => StatusCode::SERVICE_UNAVAILABLE,
    };
    let health = Health {
        healthy: status.is_success(),
        version: env!("CARGO_PKG_VERSION"),
        last_backup_at: backups.first().map(|b| b.taken_at),
        backup_overdue: backup::is_overdue(backups.first()),
    };
    (status, Json(health))
}
