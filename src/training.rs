//! The weekly training plan and the sessions that were done.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use jiff::{ToSpan, civil::Date};
use serde::{Deserialize, Serialize};
use sqlx::{AssertSqlSafe, SqlitePool};
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    AppState,
    diet::PlanStart,
    error::{ApiError, ErrorBody},
    standard_training::{self, LEVELS},
    weight::{self, check_not_future, check_range, utc_today},
};

/// The next level is suggested after this many days in which most workouts were done.
const REVIEW_DAYS: i64 = 14;
const READY_SHARE: f64 = 0.8;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(get_plan))
        .routes(routes!(create_standard_plan))
        .routes(routes!(undo_plan))
        .routes(routes!(get_week))
        .routes(routes!(get_day))
        .routes(routes!(put_planned, delete_planned))
        .routes(routes!(add_session))
        .routes(routes!(delete_session))
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize, ToSchema, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(rename_all = "snake_case")]
pub enum Sport {
    Walking,
    Cycling,
    /// Bodyweight exercises at home.
    Home,
    Running,
    Swimming,
    Other,
}

impl Sport {
    /// Energy use as a multiple of rest, at an easy to moderate pace. Rounded from the Compendium of
    /// Physical Activities.
    fn intensity(self) -> f64 {
        match self {
            Self::Walking => 3.5,
            Self::Cycling | Self::Swimming => 5.8,
            Self::Home | Self::Other => 3.5,
            Self::Running => 7.0,
        }
    }

    /// Only what the session adds, because rest is already part of the daily needs.
    fn kcal(self, minutes: i64, kg: f64) -> i64 {
        ((self.intensity() - 1.0) * kg * minutes as f64 / 60.0).round() as i64
    }
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize, ToSchema, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(rename_all = "snake_case")]
pub enum Season {
    Warm,
    Cold,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize, ToSchema)]
pub struct Workout {
    pub sport: Sport,
    pub name: String,
    pub minutes: i64,
    /// What to do, one instruction each.
    pub steps: Vec<String>,
}

#[derive(Serialize, ToSchema, sqlx::FromRow)]
pub struct TrainingPlan {
    #[schema(format = Date)]
    starts_on: String,
    /// From 1, the easiest. For a plan by an AI model, the closest one.
    level: i64,
    season: Season,
    /// One workout or null for each day, starting on Monday.
    #[sqlx(json)]
    week: Vec<Option<Workout>>,
    /// Why an AI model wrote this plan. Missing for standard plans.
    reason: Option<String>,
    /// Whether the plan before this one can be brought back.
    can_undo: bool,
}

impl TrainingPlan {
    pub fn minutes(&self) -> i64 {
        self.week.iter().flatten().map(|w| w.minutes).sum()
    }
}

const PLAN_QUERY: &str = "SELECT starts_on, level, season, week, reason, \
    undo_id IS NOT NULL AS can_undo FROM training_plan";

pub async fn load_plan_for(
    pool: &SqlitePool,
    day: Date,
) -> Result<Option<TrainingPlan>, sqlx::Error> {
    sqlx::query_as(AssertSqlSafe(format!(
        "{PLAN_QUERY} WHERE starts_on <= ? ORDER BY id DESC LIMIT 1"
    )))
    .bind(day.to_string())
    .fetch_optional(pool)
    .await
}

pub async fn load_latest_plan(pool: &SqlitePool) -> Result<Option<TrainingPlan>, sqlx::Error> {
    sqlx::query_as(AssertSqlSafe(format!(
        "{PLAN_QUERY} ORDER BY id DESC LIMIT 1"
    )))
    .fetch_optional(pool)
    .await
}

/// The newest plan that the user chose, rather than an AI model.
pub async fn load_chosen_plan(pool: &SqlitePool) -> Result<Option<TrainingPlan>, sqlx::Error> {
    sqlx::query_as(AssertSqlSafe(format!(
        "{PLAN_QUERY} WHERE reason IS NULL ORDER BY id DESC LIMIT 1"
    )))
    .fetch_optional(pool)
    .await
}

/// Saves a plan written by an AI model, which can be undone.
pub async fn save_ai_plan(
    pool: &SqlitePool,
    starts_on: Date,
    week: &[Option<Workout>],
    reason: &str,
) -> anyhow::Result<()> {
    let minutes = week.iter().flatten().map(|w| w.minutes).sum();
    sqlx::query(
        "INSERT INTO training_plan (starts_on, level, season, week, reason, undo_id) \
         VALUES (?, ?, ?, ?, ?, (SELECT max(id) FROM training_plan))",
    )
    .bind(starts_on.to_string())
    .bind(standard_training::nearest_level(minutes) as i64)
    .bind(standard_training::season(starts_on))
    .bind(serde_json::to_string(week)?)
    .bind(reason)
    .execute(pool)
    .await?;
    Ok(())
}

/// Bring back the plan before the newest one. The plan that is undone keeps its days.
#[utoipa::path(
    post,
    path = "/training/plan/undo",
    responses((status = 204), (status = 422, body = ErrorBody))
)]
async fn undo_plan(
    State(state): State<AppState>,
    Json(PlanStart { starts_on }): Json<PlanStart>,
) -> Result<StatusCode, ApiError> {
    check_not_future(starts_on)?;
    let inserted = sqlx::query(
        "INSERT INTO training_plan (starts_on, level, season, week, reason, undo_id) \
         SELECT ?, level, season, week, reason, undo_id FROM training_plan \
         WHERE id = (SELECT undo_id FROM training_plan ORDER BY id DESC LIMIT 1)",
    )
    .bind(starts_on.to_string())
    .execute(&state.pool)
    .await?;
    if inserted.rows_affected() == 0 {
        return Err(ApiError::Invalid("Non c'è un piano precedente.".into()));
    }
    Ok(StatusCode::NO_CONTENT)
}

async fn load_planned(pool: &SqlitePool, day: Date) -> Result<Option<Workout>, sqlx::Error> {
    let index = day.weekday().to_monday_zero_offset() as usize;
    let plan = load_plan_for(pool, day).await?;
    Ok(plan.and_then(|mut p| p.week.get_mut(index).and_then(Option::take)))
}

#[derive(Serialize, ToSchema)]
struct TrainingStatus {
    plan: Option<TrainingPlan>,
    /// The highest level.
    levels: usize,
    /// The season now, which can differ from the season of the plan.
    season: Season,
    /// Set when the last two weeks went well enough for the next level.
    suggested_level: Option<i64>,
}

/// Get the current training plan.
#[utoipa::path(get, path = "/training/plan", responses((status = 200, body = TrainingStatus)))]
async fn get_plan(State(state): State<AppState>) -> Result<Json<TrainingStatus>, ApiError> {
    let plan = load_latest_plan(&state.pool).await?;
    let suggested_level = match &plan {
        Some(plan) => suggest_level(&state.pool, plan).await?,
        None => None,
    };
    Ok(Json(TrainingStatus {
        plan,
        levels: LEVELS,
        season: standard_training::season(utc_today()),
        suggested_level,
    }))
}

async fn suggest_level(pool: &SqlitePool, plan: &TrainingPlan) -> anyhow::Result<Option<i64>> {
    // Today is not over yet.
    let from = utc_today() - REVIEW_DAYS.days();
    // An AI model decides about its own plans.
    if plan.reason.is_some()
        || plan.level >= LEVELS as i64
        || plan.starts_on.parse::<Date>()? > from
    {
        return Ok(None);
    }
    let (mut planned, mut done) = (0, 0);
    for offset in 0..REVIEW_DAYS {
        if let Some(workout) = load_day(pool, from + offset.days()).await?.planned {
            planned += 1;
            done += i32::from(workout.status == Some(WorkoutStatus::Done));
        }
    }
    let ready = f64::from(done) >= f64::from(planned) * READY_SHARE;
    Ok(ready.then_some(plan.level + 1))
}

#[derive(Deserialize, ToSchema)]
struct NewTrainingPlan {
    /// Today, in the user's time zone.
    #[schema(value_type = String, format = Date)]
    starts_on: Date,
    level: usize,
}

/// Start one of the standard weeks, in the version for the season.
#[utoipa::path(
    post,
    path = "/training/plan/standard",
    responses((status = 204), (status = 422, body = ErrorBody))
)]
async fn create_standard_plan(
    State(state): State<AppState>,
    Json(NewTrainingPlan { starts_on, level }): Json<NewTrainingPlan>,
) -> Result<StatusCode, ApiError> {
    check_not_future(starts_on)?;
    if !(1..=LEVELS).contains(&level) {
        return Err(ApiError::Invalid(format!("Il livello va da 1 a {LEVELS}.")));
    }
    let season = standard_training::season(starts_on);
    let week = serde_json::to_string(&standard_training::week(level, season))?;
    sqlx::query("INSERT INTO training_plan (starts_on, level, season, week) VALUES (?, ?, ?, ?)")
        .bind(starts_on.to_string())
        .bind(level as i64)
        .bind(season)
        .bind(week)
        .execute(&state.pool)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize, ToSchema, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(rename_all = "snake_case")]
pub enum WorkoutStatus {
    Done,
    Skipped,
}

#[derive(Serialize, ToSchema)]
pub struct DayWorkout {
    #[serde(flatten)]
    pub workout: Workout,
    /// Missing until the workout is logged.
    pub status: Option<WorkoutStatus>,
    /// How long it really took. Zero until it is done.
    pub done_minutes: i64,
    pub kcal: Option<i64>,
}

/// Something the user did outside the plan.
#[derive(Serialize, ToSchema)]
pub struct Session {
    id: i64,
    pub sport: Sport,
    pub minutes: i64,
    pub kcal: Option<i64>,
}

#[derive(Serialize, ToSchema)]
pub struct TrainingDay {
    #[schema(value_type = String, format = Date)]
    day: Date,
    /// Missing on rest days and without a plan.
    pub planned: Option<DayWorkout>,
    pub sessions: Vec<Session>,
    pub has_plan: bool,
}

#[derive(sqlx::FromRow)]
struct LogRow {
    id: i64,
    sport: Sport,
    status: WorkoutStatus,
    minutes: i64,
    kcal: Option<i64>,
    planned: Option<String>,
}

pub async fn load_day(pool: &SqlitePool, day: Date) -> anyhow::Result<TrainingDay> {
    let rows: Vec<LogRow> = sqlx::query_as(
        "SELECT id, sport, status, minutes, kcal, planned FROM training_log WHERE day = ? ORDER BY id",
    )
    .bind(day.to_string())
    .fetch_all(pool)
    .await?;
    let mut planned = load_planned(pool, day).await?.map(|workout| DayWorkout {
        workout,
        status: None,
        done_minutes: 0,
        kcal: None,
    });
    let mut sessions = Vec::new();
    for row in rows {
        match row.planned {
            Some(copy) => {
                planned = Some(DayWorkout {
                    workout: serde_json::from_str(&copy)?,
                    status: Some(row.status),
                    done_minutes: row.minutes,
                    kcal: row.kcal,
                });
            }
            None => sessions.push(Session {
                id: row.id,
                sport: row.sport,
                minutes: row.minutes,
                kcal: row.kcal,
            }),
        }
    }
    Ok(TrainingDay {
        day,
        planned,
        sessions,
        has_plan: load_plan_for(pool, day).await?.is_some(),
    })
}

/// Get the workout of a day and what was done.
#[utoipa::path(
    get,
    path = "/training/days/{day}",
    params(("day" = String, Path, format = Date)),
    responses((status = 200, body = TrainingDay))
)]
async fn get_day(
    State(state): State<AppState>,
    Path(day): Path<Date>,
) -> Result<Json<TrainingDay>, ApiError> {
    Ok(Json(load_day(&state.pool, day).await?))
}

/// Get all seven days of the week that a day is in, starting on Monday.
#[utoipa::path(
    get,
    path = "/training/weeks/{day}",
    params(("day" = String, Path, format = Date)),
    responses((status = 200, body = Vec<TrainingDay>))
)]
async fn get_week(
    State(state): State<AppState>,
    Path(day): Path<Date>,
) -> Result<Json<Vec<TrainingDay>>, ApiError> {
    let mut week = Vec::with_capacity(7);
    for day in monday_of(day)?.series(1.day()).take(7) {
        week.push(load_day(&state.pool, day).await?);
    }
    Ok(Json(week))
}

pub fn monday_of(day: Date) -> Result<Date, jiff::Error> {
    day.checked_sub(i64::from(day.weekday().to_monday_zero_offset()).days())
}

async fn estimate(
    pool: &SqlitePool,
    sport: Sport,
    minutes: i64,
) -> Result<Option<i64>, sqlx::Error> {
    let kg = weight::latest_trend(pool).await?;
    Ok(kg.map(|kg| sport.kcal(minutes, kg)))
}

fn check_minutes(minutes: i64) -> Result<(), ApiError> {
    check_range("La durata", minutes as f64, 1.0, 600.0, "minuti")
}

#[derive(Deserialize, ToSchema)]
struct NewWorkoutStatus {
    status: WorkoutStatus,
    /// How long it took. Without it, as long as planned.
    minutes: Option<i64>,
}

/// Log the workout of a day as done or skipped.
#[utoipa::path(
    put,
    path = "/training/days/{day}/planned",
    params(("day" = String, Path, format = Date)),
    responses((status = 204), (status = 422, body = ErrorBody))
)]
async fn put_planned(
    State(state): State<AppState>,
    Path(day): Path<Date>,
    Json(NewWorkoutStatus { status, minutes }): Json<NewWorkoutStatus>,
) -> Result<StatusCode, ApiError> {
    check_not_future(day)?;
    let workout = load_day(&state.pool, day)
        .await?
        .planned
        .ok_or_else(|| ApiError::Invalid("Per quel giorno il piano non prevede attività.".into()))?
        .workout;
    let minutes = match status {
        WorkoutStatus::Done => minutes.unwrap_or(workout.minutes),
        WorkoutStatus::Skipped => 0,
    };
    let kcal = match status {
        WorkoutStatus::Done => {
            check_minutes(minutes)?;
            estimate(&state.pool, workout.sport, minutes).await?
        }
        WorkoutStatus::Skipped => None,
    };
    sqlx::query(
        "INSERT INTO training_log (day, sport, status, minutes, kcal, planned) \
         VALUES (?, ?, ?, ?, ?, ?) \
         ON CONFLICT (day) WHERE planned IS NOT NULL DO UPDATE SET \
         status = excluded.status, minutes = excluded.minutes, kcal = excluded.kcal",
    )
    .bind(day.to_string())
    .bind(workout.sport)
    .bind(status)
    .bind(minutes)
    .bind(kcal)
    .bind(serde_json::to_string(&workout)?)
    .execute(&state.pool)
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Remove the log of a day's workout, so that it is only planned again.
#[utoipa::path(
    delete,
    path = "/training/days/{day}/planned",
    params(("day" = String, Path, format = Date)),
    responses((status = 204))
)]
async fn delete_planned(
    State(state): State<AppState>,
    Path(day): Path<Date>,
) -> Result<StatusCode, ApiError> {
    sqlx::query("DELETE FROM training_log WHERE day = ? AND planned IS NOT NULL")
        .bind(day.to_string())
        .execute(&state.pool)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize, ToSchema)]
struct NewSession {
    sport: Sport,
    minutes: i64,
}

/// Add something the user did outside the plan.
#[utoipa::path(
    post,
    path = "/training/days/{day}/sessions",
    params(("day" = String, Path, format = Date)),
    responses((status = 204), (status = 422, body = ErrorBody))
)]
async fn add_session(
    State(state): State<AppState>,
    Path(day): Path<Date>,
    Json(NewSession { sport, minutes }): Json<NewSession>,
) -> Result<StatusCode, ApiError> {
    check_not_future(day)?;
    check_minutes(minutes)?;
    sqlx::query(
        "INSERT INTO training_log (day, sport, status, minutes, kcal) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(day.to_string())
    .bind(sport)
    .bind(WorkoutStatus::Done)
    .bind(minutes)
    .bind(estimate(&state.pool, sport, minutes).await?)
    .execute(&state.pool)
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Remove something the user did outside the plan.
#[utoipa::path(
    delete,
    path = "/training/sessions/{id}",
    params(("id" = i64, Path)),
    responses((status = 204))
)]
async fn delete_session(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    sqlx::query("DELETE FROM training_log WHERE id = ? AND planned IS NULL")
        .bind(id)
        .execute(&state.pool)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calories_leave_out_what_rest_would_take() {
        // 2.5 times rest, for half an hour at 80 kg.
        assert_eq!(Sport::Walking.kcal(30, 80.0), 100);
    }
}
