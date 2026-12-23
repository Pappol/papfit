//! The weekly report, calculated from the logged data.

use axum::{
    Json,
    extract::{Path, State},
};
use jiff::{ToSpan, civil::Date};
use serde::Serialize;
use sqlx::SqlitePool;
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    AppState, diet,
    error::ApiError,
    sleep::{self, SleepReport},
    training::{self, WorkoutStatus},
    weight::{self, WeightReport},
};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(get_report))
}

#[derive(Default, Serialize, ToSchema)]
struct DietReport {
    planned_meals: usize,
    eaten_meals: usize,
    skipped_meals: usize,
    extras: usize,
    extras_kcal: i64,
    /// Days on which every planned meal was logged. Only these say how much was eaten.
    complete_days: i64,
    /// Average over the complete days.
    average_kcal: Option<i64>,
    average_target_kcal: Option<i64>,
}

#[derive(Default, Serialize, ToSchema)]
struct TrainingReport {
    planned: i64,
    done: i64,
    /// Everything that was done, planned or not.
    minutes: i64,
    kcal: i64,
}

#[derive(Serialize, ToSchema)]
pub struct Report {
    /// The Monday that the week starts on.
    #[schema(value_type = String, format = Date)]
    from: Date,
    #[schema(value_type = String, format = Date)]
    to: Date,
    /// Missing without a weight in this week.
    weight: Option<WeightReport>,
    diet: DietReport,
    training: TrainingReport,
    /// Missing without a night in this week.
    sleep: Option<SleepReport>,
}

/// Get the report of a week, from its Monday up to and including a day.
#[utoipa::path(
    get,
    path = "/report/{day}",
    params(("day" = String, Path, format = Date)),
    responses((status = 200, body = Report))
)]
async fn get_report(
    State(state): State<AppState>,
    Path(to): Path<Date>,
) -> Result<Json<Report>, ApiError> {
    Ok(Json(load(&state.pool, to).await?))
}

pub async fn load(pool: &SqlitePool, to: Date) -> anyhow::Result<Report> {
    let from = training::monday_of(to)?;
    let mut diet = DietReport::default();
    let mut training = TrainingReport::default();
    let (mut kcal, mut target_kcal) = (0, 0);
    for day in from.series(1.day()).take_while(|day| *day <= to) {
        let meals = diet::load_day(pool, day).await?;
        let (eaten, skipped) = meals.count_logged();
        diet.planned_meals += meals.meals.len();
        diet.eaten_meals += eaten;
        diet.skipped_meals += skipped;
        diet.extras += meals.extras.len();
        diet.extras_kcal += meals.extras.iter().map(|e| e.kcal).sum::<i64>();
        if let Some(target) = meals.target_kcal
            && eaten + skipped == meals.meals.len()
        {
            diet.complete_days += 1;
            kcal += meals.eaten_kcal;
            target_kcal += target;
        }

        let workouts = training::load_day(pool, day).await?;
        if let Some(planned) = workouts.planned {
            training.planned += 1;
            training.done += i64::from(planned.status == Some(WorkoutStatus::Done));
            training.minutes += planned.done_minutes;
            training.kcal += planned.kcal.unwrap_or(0);
        }
        for session in workouts.sessions {
            training.minutes += session.minutes;
            training.kcal += session.kcal.unwrap_or(0);
        }
    }
    let average = |sum: i64| (diet.complete_days > 0).then(|| sum / diet.complete_days);
    diet.average_kcal = average(kcal);
    diet.average_target_kcal = average(target_kcal);
    Ok(Report {
        from,
        to,
        weight: weight::report(pool, from, to).await?,
        diet,
        training,
        sleep: sleep::report(pool, from, to).await?,
    })
}
