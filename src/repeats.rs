//! Requests that the app sends again because it never got the answer must not count twice.

use axum::{
    extract::FromRequestParts,
    http::{StatusCode, request::Parts},
};
use jiff::civil::Date;
use serde::Deserialize;
use sqlx::{AssertSqlSafe, SqlitePool};
use utoipa::ToSchema;

use crate::{error::ApiError, weight::check_not_future};

const MAX_KEY_LENGTH: usize = 64;

/// The `idempotency-key` header: a random key for one new thing, the same each time it is sent.
pub struct RequestKey(pub Option<String>);

impl<S: Sync> FromRequestParts<S> for RequestKey {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, ApiError> {
        let Some(key) = parts.headers.get("idempotency-key") else {
            return Ok(Self(None));
        };
        match key.to_str() {
            Ok(key) if (1..=MAX_KEY_LENGTH).contains(&key.len()) => Ok(Self(Some(key.into()))),
            _ => Err(ApiError::Invalid(
                "La chiave della richiesta non è valida.".into(),
            )),
        }
    }
}

#[derive(Deserialize, ToSchema)]
pub struct Undo {
    /// Today, in the user's time zone.
    #[schema(value_type = String, format = Date)]
    starts_on: Date,
    /// The plan to undo. Without it, the newest one, and then a repeated request goes back twice.
    plan_id: Option<i64>,
}

/// Starts the plan before the newest one again. `columns` are those that the plan consists of.
pub async fn undo_plan(
    pool: &SqlitePool,
    table: &'static str,
    columns: &'static str,
    Undo { starts_on, plan_id }: Undo,
) -> Result<StatusCode, ApiError> {
    check_not_future(starts_on)?;
    let inserted = sqlx::query(AssertSqlSafe(format!(
        "INSERT INTO {table} (starts_on, {columns}, undo_id, undoes_id) \
         SELECT ?, {columns}, undo_id, (SELECT max(id) FROM {table}) FROM {table} \
         WHERE id = (SELECT undo_id FROM {table} \
                     WHERE id = (SELECT max(id) FROM {table}) AND id = coalesce(?, id))"
    )))
    .bind(starts_on.to_string())
    .bind(plan_id)
    .execute(pool)
    .await?;
    if inserted.rows_affected() > 0 {
        return Ok(StatusCode::NO_CONTENT);
    }
    let (newest, already_undone): (Option<i64>, bool) = sqlx::query_as(AssertSqlSafe(format!(
        "SELECT (SELECT max(id) FROM {table}), \
         EXISTS (SELECT 1 FROM {table} WHERE undoes_id = ?)"
    )))
    .bind(plan_id)
    .fetch_one(pool)
    .await?;
    if already_undone {
        return Ok(StatusCode::NO_CONTENT);
    }
    let problem = if plan_id.is_some() && plan_id != newest {
        "Il piano è cambiato nel frattempo. Ricarica la pagina."
    } else {
        "Non c'è un piano precedente."
    };
    Err(ApiError::Invalid(problem.into()))
}
