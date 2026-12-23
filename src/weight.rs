//! Weigh-ins, the goal, and everything calculated from them.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use jiff::{SignedDuration, Timestamp, ToSpan, civil::Date, tz::TimeZone};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    AppState,
    error::{ApiError, ErrorBody},
};

/// How much of the gap between trend and scale closes each day, as in The Hacker's Diet.
const SMOOTHING: f64 = 0.1;
const MILESTONE_KG: f64 = 2.0;
/// The lowest body mass index that counts as a healthy weight.
const MIN_BMI: f64 = 18.5;
/// The weekly change compares the trend with at least this many days earlier.
const CHANGE_MIN_DAYS: i64 = 14;
/// Beyond this age, an earlier weight says little about the current pace.
const CHANGE_MAX_DAYS: i64 = 42;
/// Slower than this, a forecast would be a guess.
const FORECAST_MIN_WEEKLY_KG: f64 = 0.05;
const FORECAST_MAX_DAYS: f64 = 3.0 * 365.0;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(get_weight))
        .routes(routes!(put_weigh_in, delete_weigh_in))
        .routes(routes!(put_goal))
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, ToSchema)]
pub struct WeighIn {
    #[schema(value_type = String, format = Date)]
    pub day: Date,
    kg: f64,
    /// The smoothed weight, which hides daily changes in body water.
    pub trend_kg: f64,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, ToSchema, sqlx::FromRow)]
pub struct Goal {
    pub height_cm: f64,
    pub target_kg: f64,
}

#[derive(Debug, PartialEq, Serialize, ToSchema)]
pub struct Milestone {
    lost_kg: f64,
    /// The trend weight that reaches this milestone.
    kg: f64,
    is_goal: bool,
    #[schema(value_type = Option<String>, format = Date)]
    reached_on: Option<Date>,
}

#[derive(Serialize, ToSchema)]
pub struct Weight {
    /// Oldest first.
    pub weigh_ins: Vec<WeighIn>,
    goal: Option<Goal>,
    /// Change of the trend per week over the last few weeks. Missing until there is enough data.
    pub weekly_change_kg: Option<f64>,
    /// When the trend reaches the goal at the current pace.
    #[schema(value_type = Option<String>, format = Date)]
    goal_forecast: Option<Date>,
    /// Largest weight first. Without a goal, ends with the next one to reach.
    milestones: Vec<Milestone>,
}

/// Get all weigh-ins with their trend, the goal and the progress towards it.
#[utoipa::path(get, path = "/weight", responses((status = 200, body = Weight)))]
async fn get_weight(State(state): State<AppState>) -> Result<Json<Weight>, ApiError> {
    Ok(Json(load(&state.pool).await?))
}

pub async fn load(pool: &SqlitePool) -> Result<Weight, sqlx::Error> {
    let weigh_ins = trend(load_weigh_ins(pool).await?);
    let goal = load_goal(pool).await?;
    let weekly_change_kg = weekly_change(&weigh_ins);
    Ok(Weight {
        goal,
        weekly_change_kg,
        goal_forecast: goal.and_then(|g| forecast(&weigh_ins, weekly_change_kg?, g.target_kg)),
        milestones: milestones(&weigh_ins, goal.map(|g| g.target_kg)),
        weigh_ins,
    })
}

#[derive(Deserialize, ToSchema)]
struct NewWeighIn {
    kg: f64,
}

/// Enter the weight for a day, replacing any weight already entered for it.
#[utoipa::path(
    put,
    path = "/weight/{day}",
    params(("day" = String, Path, format = Date)),
    responses((status = 204), (status = 422, body = ErrorBody))
)]
async fn put_weigh_in(
    State(state): State<AppState>,
    Path(day): Path<Date>,
    Json(NewWeighIn { kg }): Json<NewWeighIn>,
) -> Result<StatusCode, ApiError> {
    check_range("Peso", kg, 30.0, 300.0, "kg")?;
    check_not_future(day)?;
    sqlx::query(
        "INSERT INTO weigh_in (day, kg) VALUES (?, ?) ON CONFLICT (day) DO UPDATE SET kg = excluded.kg",
    )
    .bind(day.to_string())
    .bind(kg)
    .execute(&state.pool)
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Remove the weight entered for a day.
#[utoipa::path(
    delete,
    path = "/weight/{day}",
    params(("day" = String, Path, format = Date)),
    responses((status = 204))
)]
async fn delete_weigh_in(
    State(state): State<AppState>,
    Path(day): Path<Date>,
) -> Result<StatusCode, ApiError> {
    sqlx::query("DELETE FROM weigh_in WHERE day = ?")
        .bind(day.to_string())
        .execute(&state.pool)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Set the height and target weight.
#[utoipa::path(
    put,
    path = "/goal",
    responses((status = 204), (status = 422, body = ErrorBody))
)]
async fn put_goal(
    State(state): State<AppState>,
    Json(goal): Json<Goal>,
) -> Result<StatusCode, ApiError> {
    check_range("Altezza", goal.height_cm, 120.0, 230.0, "cm")?;
    check_range("Peso obiettivo", goal.target_kg, 30.0, 300.0, "kg")?;
    let lowest = MIN_BMI * (goal.height_cm / 100.0).powi(2);
    if goal.target_kg < lowest {
        return Err(ApiError::Invalid(format!(
            "Il peso sano più basso per questa altezza è {} kg.",
            // Rounded up, so that entering the suggested number works.
            format!("{:.1}", (lowest * 10.0).ceil() / 10.0).replace('.', ",")
        )));
    }
    sqlx::query(
        "INSERT INTO goal (id, height_cm, target_kg) VALUES (1, ?, ?) \
         ON CONFLICT (id) DO UPDATE SET height_cm = excluded.height_cm, target_kg = excluded.target_kg",
    )
    .bind(goal.height_cm)
    .bind(goal.target_kg)
    .execute(&state.pool)
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

pub fn utc_today() -> Date {
    TimeZone::UTC.to_datetime(Timestamp::now()).date()
}

pub fn check_not_future(day: Date) -> Result<(), ApiError> {
    // The user's day can be ahead of the server's, but never by more than one.
    if day > utc_today() + 1.day() {
        return Err(ApiError::Invalid("La data è nel futuro.".into()));
    }
    Ok(())
}

pub fn check_range(name: &str, value: f64, min: f64, max: f64, unit: &str) -> Result<(), ApiError> {
    if (min..=max).contains(&value) {
        return Ok(());
    }
    Err(ApiError::Invalid(format!(
        "{name}: inserisci un valore tra {min} e {max} {unit}."
    )))
}

pub async fn load_goal(pool: &SqlitePool) -> Result<Option<Goal>, sqlx::Error> {
    sqlx::query_as("SELECT height_cm, target_kg FROM goal")
        .fetch_optional(pool)
        .await
}

#[derive(Serialize, ToSchema)]
pub struct WeightReport {
    trend_kg: f64,
    /// Compared with the last weight before this period. Missing without one.
    change_kg: Option<f64>,
    /// Missing without a goal, and zero once it is reached.
    to_goal_kg: Option<f64>,
    /// The milestones reached in this period.
    milestones: Vec<Milestone>,
}

pub async fn report(
    pool: &SqlitePool,
    from: Date,
    to: Date,
) -> Result<Option<WeightReport>, sqlx::Error> {
    let mut weigh_ins = trend(load_weigh_ins(pool).await?);
    weigh_ins.retain(|w| w.day <= to);
    let Some(latest) = weigh_ins.last().filter(|w| w.day >= from) else {
        return Ok(None);
    };
    let before = weigh_ins.iter().rev().find(|w| w.day < from);
    let target_kg = load_goal(pool).await?.map(|g| g.target_kg);
    let mut milestones = milestones(&weigh_ins, target_kg);
    milestones.retain(|m| m.reached_on.is_some_and(|day| day >= from));
    Ok(Some(WeightReport {
        trend_kg: latest.trend_kg,
        change_kg: before.map(|b| latest.trend_kg - b.trend_kg),
        to_goal_kg: target_kg.map(|target| (latest.trend_kg - target).max(0.0)),
        milestones,
    }))
}

pub async fn latest_trend(pool: &SqlitePool) -> Result<Option<f64>, sqlx::Error> {
    Ok(trend(load_weigh_ins(pool).await?)
        .last()
        .map(|w| w.trend_kg))
}

async fn load_weigh_ins(pool: &SqlitePool) -> Result<Vec<(Date, f64)>, sqlx::Error> {
    let rows: Vec<(String, f64)> = sqlx::query_as("SELECT day, kg FROM weigh_in ORDER BY day")
        .fetch_all(pool)
        .await?;
    rows.into_iter()
        .map(|(day, kg)| match day.parse() {
            Ok(day) => Ok((day, kg)),
            Err(error) => Err(sqlx::Error::Decode(Box::new(error))),
        })
        .collect()
}

fn days_between(from: Date, to: Date) -> i64 {
    from.duration_until(to).as_hours() / 24
}

/// Smooths the weights. After a gap the trend moves as far as it would have in that many days.
fn trend(weights: Vec<(Date, f64)>) -> Vec<WeighIn> {
    let mut result: Vec<WeighIn> = Vec::with_capacity(weights.len());
    for (day, kg) in weights {
        let trend_kg = result.last().map_or(kg, |previous| {
            let days = days_between(previous.day, day) as f64;
            let share = 1.0 - (1.0 - SMOOTHING).powf(days);
            previous.trend_kg + share * (kg - previous.trend_kg)
        });
        result.push(WeighIn { day, kg, trend_kg });
    }
    result
}

fn weekly_change(weigh_ins: &[WeighIn]) -> Option<f64> {
    let latest = weigh_ins.last()?;
    let (days, earlier) = weigh_ins
        .iter()
        .rev()
        .map(|w| (days_between(w.day, latest.day), w))
        .find(|(days, _)| *days >= CHANGE_MIN_DAYS)?;
    (days <= CHANGE_MAX_DAYS).then(|| (latest.trend_kg - earlier.trend_kg) / days as f64 * 7.0)
}

fn forecast(weigh_ins: &[WeighIn], weekly_change: f64, target_kg: f64) -> Option<Date> {
    let latest = weigh_ins.last()?;
    let remaining = latest.trend_kg - target_kg;
    if remaining <= 0.0 || weekly_change > -FORECAST_MIN_WEEKLY_KG {
        return None;
    }
    let days = (remaining / -weekly_change * 7.0).ceil();
    if days > FORECAST_MAX_DAYS {
        return None;
    }
    latest
        .day
        .checked_add(SignedDuration::from_hours(days as i64 * 24))
        .ok()
}

/// Milestones use the trend, so that one light morning does not count.
fn milestones(weigh_ins: &[WeighIn], target_kg: Option<f64>) -> Vec<Milestone> {
    let Some(start) = weigh_ins.first().map(|w| w.trend_kg) else {
        return Vec::new();
    };
    let milestone = |kg: f64, is_goal| Milestone {
        lost_kg: start - kg,
        kg,
        is_goal,
        reached_on: weigh_ins.iter().find(|w| w.trend_kg <= kg).map(|w| w.day),
    };
    let steps = (1..)
        .map(|n| start - f64::from(n) * MILESTONE_KG)
        .take_while(|kg| *kg > 0.0);
    match target_kg {
        Some(target) => steps
            .take_while(|kg| *kg > target)
            .map(|kg| milestone(kg, false))
            .chain((target < start).then(|| milestone(target, true)))
            .collect(),
        None => {
            let mut result = Vec::new();
            for kg in steps {
                result.push(milestone(kg, false));
                if result.last().is_some_and(|m| m.reached_on.is_none()) {
                    break;
                }
            }
            result
        }
    }
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;

    use super::*;

    /// One weigh-in every `step` days, starting on 1 January.
    fn series(step: i64, weights: &[f64]) -> Vec<WeighIn> {
        let start = date(2026, 1, 1);
        let days = (0..).map(|n| start + (n * step).days());
        trend(days.zip(weights.iter().copied()).collect())
    }

    fn assert_close(actual: f64, expected: f64) {
        assert!((actual - expected).abs() < 1e-6, "{actual} != {expected}");
    }

    #[test]
    fn trend_moves_a_tenth_of_the_way_each_day() {
        let weigh_ins = series(1, &[100.0, 90.0, 90.0]);
        assert_close(weigh_ins[0].trend_kg, 100.0);
        assert_close(weigh_ins[1].trend_kg, 99.0);
        assert_close(weigh_ins[2].trend_kg, 98.1);
    }

    #[test]
    fn a_gap_counts_as_that_many_days_at_the_new_weight() {
        let daily = series(1, &[100.0, 90.0, 90.0, 90.0]);
        let after_gap = series(3, &[100.0, 90.0]);
        assert_close(after_gap[1].trend_kg, daily[3].trend_kg);
    }

    #[test]
    fn weekly_change_needs_two_recent_weeks() {
        assert_eq!(weekly_change(&[]), None);
        assert_eq!(weekly_change(&series(13, &[100.0, 90.0])), None);
        assert_eq!(weekly_change(&series(43, &[100.0, 90.0])), None);

        let weigh_ins = series(14, &[100.0, 90.0]);
        let expected = (weigh_ins[1].trend_kg - 100.0) / 2.0;
        assert_close(weekly_change(&weigh_ins).unwrap(), expected);
    }

    #[test]
    fn forecast_continues_at_the_current_pace() {
        let weigh_ins = series(1, &[100.0]);
        let two_weeks_later = Some(date(2026, 1, 15));
        assert_eq!(forecast(&weigh_ins, -0.5, 99.0), two_weeks_later);
        assert_eq!(forecast(&weigh_ins, 0.5, 99.0), None, "gaining");
        assert_eq!(forecast(&weigh_ins, -0.01, 99.0), None, "hardly changing");
        assert_eq!(forecast(&weigh_ins, -0.06, 60.0), None, "too far away");
        assert_eq!(forecast(&weigh_ins, -0.5, 100.0), None, "already there");
    }

    #[test]
    fn milestones_lead_to_the_goal() {
        // A single light day must not reach the milestone at 98 kg. The second week does.
        let mut weights = vec![100.0, 97.0];
        weights.extend([96.0; 10]);
        let milestones = milestones(&series(1, &weights), Some(95.0));

        let summary: Vec<_> = milestones
            .iter()
            .map(|m| (m.lost_kg, m.kg, m.is_goal, m.reached_on))
            .collect();
        assert_eq!(
            summary,
            [
                (2.0, 98.0, false, Some(date(2026, 1, 8))),
                (4.0, 96.0, false, None),
                (5.0, 95.0, true, None),
            ]
        );
    }

    #[test]
    fn milestones_without_a_goal_end_with_the_next_one() {
        let kg = |weights: &[f64]| -> Vec<f64> {
            let milestones = milestones(&series(60, weights), None);
            milestones.iter().map(|m| m.kg).collect()
        };
        assert_eq!(kg(&[]), Vec::<f64>::new());
        assert_eq!(kg(&[100.0]), [98.0]);
        assert_eq!(kg(&[100.0, 95.0]), [98.0, 96.0, 94.0]);
    }
}
