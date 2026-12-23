//! How long and how well the user slept, and the least they want to sleep.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    AppState,
    error::{ApiError, ErrorBody},
    weight::{check_not_future, check_range},
};

const MINIMUM_SETTING: &str = "min_sleep_minutes";
/// What sleep medicine recommends to adults, used until the user chooses.
const DEFAULT_MINIMUM: i64 = 7 * 60;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(get_sleep))
        .routes(routes!(put_night, delete_night))
        .routes(routes!(put_minimum))
}

#[derive(Clone, Copy, Deserialize, Serialize, ToSchema)]
pub struct Rest {
    pub minutes: i64,
    /// How good it felt, from 1 to 5.
    #[schema(minimum = 1, maximum = 5)]
    pub quality: i64,
}

#[derive(Clone, Copy, Serialize, ToSchema)]
pub struct Night {
    /// The day the night ended on.
    #[schema(value_type = String, format = Date)]
    pub day: Date,
    #[serde(flatten)]
    pub rest: Rest,
}

#[derive(Serialize, ToSchema)]
struct Sleep {
    /// Oldest first.
    nights: Vec<Night>,
    /// The least the user wants to sleep each night.
    min_minutes: i64,
}

/// Get all nights and the minimum.
#[utoipa::path(get, path = "/sleep", responses((status = 200, body = Sleep)))]
async fn get_sleep(State(state): State<AppState>) -> Result<Json<Sleep>, ApiError> {
    Ok(Json(Sleep {
        nights: load_nights(&state.pool, Date::ZERO, Date::MAX).await?,
        min_minutes: load_minimum(&state.pool).await?,
    }))
}

/// Enter the night that ended on a day, replacing what was entered for it.
#[utoipa::path(
    put,
    path = "/sleep/nights/{day}",
    params(("day" = String, Path, format = Date)),
    responses((status = 204), (status = 422, body = ErrorBody))
)]
async fn put_night(
    State(state): State<AppState>,
    Path(day): Path<Date>,
    Json(Rest { minutes, quality }): Json<Rest>,
) -> Result<StatusCode, ApiError> {
    check_range("Sonno", minutes as f64 / 60.0, 0.0, 18.0, "ore")?;
    if !(1..=5).contains(&quality) {
        return Err(ApiError::Invalid("La soddisfazione va da 1 a 5.".into()));
    }
    check_not_future(day)?;
    sqlx::query(
        "INSERT INTO sleep (day, minutes, quality) VALUES (?, ?, ?) \
         ON CONFLICT (day) DO UPDATE SET minutes = excluded.minutes, quality = excluded.quality",
    )
    .bind(day.to_string())
    .bind(minutes)
    .bind(quality)
    .execute(&state.pool)
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Remove the night that ended on a day.
#[utoipa::path(
    delete,
    path = "/sleep/nights/{day}",
    params(("day" = String, Path, format = Date)),
    responses((status = 204))
)]
async fn delete_night(
    State(state): State<AppState>,
    Path(day): Path<Date>,
) -> Result<StatusCode, ApiError> {
    sqlx::query("DELETE FROM sleep WHERE day = ?")
        .bind(day.to_string())
        .execute(&state.pool)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize, ToSchema)]
struct Minimum {
    minutes: i64,
}

/// Set the least the user wants to sleep each night.
#[utoipa::path(
    put,
    path = "/sleep/minimum",
    responses((status = 204), (status = 422, body = ErrorBody))
)]
async fn put_minimum(
    State(state): State<AppState>,
    Json(Minimum { minutes }): Json<Minimum>,
) -> Result<StatusCode, ApiError> {
    check_range("Minimo", minutes as f64 / 60.0, 5.0, 12.0, "ore")?;
    sqlx::query(
        "INSERT INTO setting (key, value) VALUES (?, ?) \
         ON CONFLICT (key) DO UPDATE SET value = excluded.value",
    )
    .bind(MINIMUM_SETTING)
    .bind(minutes.to_string())
    .execute(&state.pool)
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The nights that ended in a period, oldest first.
pub async fn load_nights(
    pool: &SqlitePool,
    from: Date,
    to: Date,
) -> Result<Vec<Night>, sqlx::Error> {
    let rows: Vec<(String, i64, i64)> = sqlx::query_as(
        "SELECT day, minutes, quality FROM sleep WHERE day BETWEEN ? AND ? ORDER BY day",
    )
    .bind(from.to_string())
    .bind(to.to_string())
    .fetch_all(pool)
    .await?;
    rows.into_iter()
        .map(|(day, minutes, quality)| match day.parse() {
            Ok(day) => Ok(Night {
                day,
                rest: Rest { minutes, quality },
            }),
            Err(error) => Err(sqlx::Error::Decode(Box::new(error))),
        })
        .collect()
}

pub async fn load_minimum(pool: &SqlitePool) -> anyhow::Result<i64> {
    let minutes: Option<String> = sqlx::query_scalar("SELECT value FROM setting WHERE key = ?")
        .bind(MINIMUM_SETTING)
        .fetch_optional(pool)
        .await?;
    Ok(minutes.map_or(Ok(DEFAULT_MINIMUM), |minutes| minutes.parse())?)
}

#[derive(Serialize, ToSchema)]
pub struct SleepReport {
    /// How many nights were entered. The averages count only these.
    nights: usize,
    average_minutes: i64,
    /// From 1 to 5.
    average_quality: f64,
    min_minutes: i64,
    /// Nights with at least the minimum.
    enough_nights: usize,
}

pub async fn report(
    pool: &SqlitePool,
    from: Date,
    to: Date,
) -> anyhow::Result<Option<SleepReport>> {
    let nights = load_nights(pool, from, to).await?;
    if nights.is_empty() {
        return Ok(None);
    }
    let min_minutes = load_minimum(pool).await?;
    let average = |value: fn(&Night) -> i64| {
        nights.iter().map(value).sum::<i64>() as f64 / nights.len() as f64
    };
    Ok(Some(SleepReport {
        nights: nights.len(),
        average_minutes: average(|n| n.rest.minutes).round() as i64,
        average_quality: average(|n| n.rest.quality),
        min_minutes,
        enough_nights: nights
            .iter()
            .filter(|n| n.rest.minutes >= min_minutes)
            .count(),
    }))
}
