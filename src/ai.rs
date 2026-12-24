//! What an AI model needs to review the progress, and the plans that it sends back.
//!
//! Its plans apply without approval, so everything that keeps them safe is checked here.

use std::collections::BTreeSet;

use axum::{
    Json,
    extract::{Query, State},
};
use jiff::{ToSpan, civil::Date};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    AppState,
    dates::{check_not_future, monday_of, utc_today},
    diet::{self, Body, Extra, Meal, Needs, PlannedMeal, Status},
    error::{ApiError, ErrorBody, check_range},
    reminders,
    report::{self, Report},
    sleep::{self, Night},
    standard_training,
    training::{self, TrainingDay, TrainingPlan, Workout},
    weight::{self, Weight},
};

/// About 0.7 kg a week.
const MAX_DEFICIT_KCAL: i64 = 750;
/// How far a plan can be from the needs when there is nothing left to lose.
const MAINTENANCE_MARGIN_KCAL: i64 = 100;
/// The calories of a day can differ this much from the target.
const DAY_MARGIN: f64 = 0.05;
/// Losing more than this share of the weight in a week is too fast to eat even less.
const MAX_WEEKLY_LOSS: f64 = 0.01;

const MAX_WEEK_MINUTES: i64 = 300;
const MAX_WORKOUT_MINUTES: i64 = 90;
/// How much longer than a week ago the training week can get.
const MAX_WEEK_GROWTH: f64 = 1.25;

const MAX_REASON_LENGTH: usize = 600;
const MAX_TEXT_LENGTH: usize = 200;
const MAX_LINES: usize = 12;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(get_context))
        .routes(routes!(create_diet_plan))
        .routes(routes!(create_training_plan))
}

#[derive(Serialize, ToSchema)]
struct DietLimits {
    min_target_kcal: i64,
    max_target_kcal: i64,
}

async fn load_diet_limits(pool: &SqlitePool) -> anyhow::Result<Option<DietLimits>> {
    let (Some(body), Some(needs), Some(goal)) = (
        diet::load_body(pool).await?,
        diet::load_needs(pool).await?,
        weight::load_goal(pool).await?,
    ) else {
        return Ok(None);
    };
    let weight = weight::load(pool).await?;
    let Some(kg) = weight.weigh_ins.last().map(|w| w.trend_kg) else {
        return Ok(None);
    };
    let max_target_kcal = needs.maintenance_kcal + MAINTENANCE_MARGIN_KCAL;
    if kg <= goal.target_kg {
        return Ok(Some(DietLimits {
            min_target_kcal: needs.maintenance_kcal - MAINTENANCE_MARGIN_KCAL,
            max_target_kcal,
        }));
    }
    let mut min = (needs.maintenance_kcal - MAX_DEFICIT_KCAL)
        .max(body.sex.lowest_kcal())
        .min(needs.maintenance_kcal);
    let too_fast = weight
        .weekly_change_kg
        .is_some_and(|change| change < -MAX_WEEKLY_LOSS * kg);
    if too_fast && let Some(plan) = diet::load_latest_plan(pool).await? {
        min = min.max(plan.target_kcal.min(needs.maintenance_kcal));
    }
    Ok(Some(DietLimits {
        min_target_kcal: min,
        max_target_kcal,
    }))
}

#[derive(Serialize, ToSchema)]
struct TrainingLimits {
    max_week_minutes: i64,
    max_workout_minutes: i64,
    min_rest_days: usize,
}

async fn load_training_limits(pool: &SqlitePool) -> anyhow::Result<TrainingLimits> {
    // Compared with a week ago, so that several plans in a row cannot add up.
    let before = training::load_plan_for(pool, utc_today() - 7.days()).await?;
    let chosen = training::load_chosen_plan(pool).await?;
    let base = [before, chosen]
        .iter()
        .flatten()
        .map(TrainingPlan::minutes)
        .chain([standard_training::week_minutes(1)])
        .max()
        .unwrap_or_default();
    Ok(TrainingLimits {
        max_week_minutes: ((base as f64 * MAX_WEEK_GROWTH) as i64).min(MAX_WEEK_MINUTES),
        max_workout_minutes: MAX_WORKOUT_MINUTES,
        min_rest_days: 1,
    })
}

#[derive(Deserialize, IntoParams)]
struct Period {
    /// How many weeks to look back, from 1 to 12.
    #[serde(default = "default_weeks")]
    weeks: i64,
}

fn default_weeks() -> i64 {
    4
}

#[derive(Serialize, ToSchema)]
struct LoggedMeal {
    meal: Meal,
    name: String,
    kcal: i64,
    /// Missing when the meal was neither eaten nor skipped, so nothing is known about it.
    status: Option<Status>,
    /// The dish of the plan that the user replaced with this one.
    swapped_from: Option<String>,
}

#[derive(Serialize, ToSchema)]
struct LoggedDay {
    target_kcal: Option<i64>,
    eaten_kcal: i64,
    meals: Vec<LoggedMeal>,
    extras: Vec<Extra>,
    training: TrainingDay,
    /// The night that ended on this day. Missing when it was not entered.
    sleep: Option<Night>,
}

#[derive(Serialize, ToSchema)]
struct Context {
    #[schema(value_type = String, format = Date)]
    today: Date,
    body: Option<Body>,
    needs: Option<Needs>,
    weight: Weight,
    /// Missing until the body details, a weight and a goal are entered.
    diet_limits: Option<DietLimits>,
    training_limits: TrainingLimits,
    diet_plan: Option<diet::Plan>,
    training_plan: Option<TrainingPlan>,
    /// One for each week, oldest first. The last one is not over yet.
    reports: Vec<Report>,
    /// Oldest first.
    days: Vec<LoggedDay>,
}

/// Get everything that a review of the progress needs.
#[utoipa::path(
    get,
    path = "/ai/context",
    params(Period),
    responses((status = 200, body = Context), (status = 422, body = ErrorBody))
)]
async fn get_context(
    State(state): State<AppState>,
    Query(Period { weeks }): Query<Period>,
) -> Result<Json<Context>, ApiError> {
    let pool = &state.pool;
    check_range("Periodo", weeks as f64, 1.0, 12.0, "settimane")?;
    let today = reminders::load_today(pool).await?;
    let monday = monday_of(today)?;
    let first = monday - (7 * (weeks - 1)).days();

    let mut reports = Vec::new();
    for week in 0..weeks {
        let sunday = first + (7 * week + 6).days();
        reports.push(report::load(pool, sunday.min(today)).await?);
    }
    let nights = sleep::load_nights(pool, first, today).await?;
    let meals = diet::load_days(pool, first, today).await?;
    let workouts = training::load_days(pool, first, today).await?;
    let mut days = Vec::new();
    for (diet, training) in meals.into_iter().zip(workouts) {
        days.push(LoggedDay {
            target_kcal: diet.target_kcal,
            eaten_kcal: diet.eaten_kcal,
            meals: diet
                .meals
                .into_iter()
                .map(|m| LoggedMeal {
                    meal: m.planned.meal,
                    name: m.planned.name,
                    kcal: m.kcal,
                    status: m.status,
                    swapped_from: m.swapped_from,
                })
                .collect(),
            extras: diet.extras,
            sleep: nights.iter().find(|n| n.day == training.day).copied(),
            training,
        });
    }
    let mut weight = weight::load(pool).await?;
    weight.weigh_ins.retain(|w| w.day >= first);
    Ok(Json(Context {
        today,
        body: diet::load_body(pool).await?,
        needs: diet::load_needs(pool).await?,
        weight,
        diet_limits: load_diet_limits(pool).await?,
        training_limits: load_training_limits(pool).await?,
        diet_plan: diet::load_latest_plan(pool).await?,
        training_plan: training::load_latest_plan(pool).await?,
        reports,
        days,
    }))
}

/// Collects every problem of a plan, so that they can all be fixed at once.
#[derive(Default)]
struct Problems(Vec<String>);

impl Problems {
    fn check(&mut self, ok: bool, problem: impl FnOnce() -> String) {
        if !ok {
            self.0.push(problem());
        }
    }

    fn check_text(&mut self, place: &str, text: &str, max: usize) {
        let length = text.trim().chars().count();
        self.check((1..=max).contains(&length), || {
            format!("{place}: il testo deve avere da 1 a {max} caratteri.")
        });
    }

    fn into_result(self) -> Result<(), ApiError> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(ApiError::Invalid(self.0.join(" ")))
        }
    }
}

const WEEKDAYS: [&str; 7] = [
    "Lunedì",
    "Martedì",
    "Mercoledì",
    "Giovedì",
    "Venerdì",
    "Sabato",
    "Domenica",
];

/// Earlier days keep the plan they had.
fn check_start(starts_on: Date) -> Result<(), ApiError> {
    check_not_future(starts_on)?;
    if starts_on < utc_today() - 1.day() {
        return Err(ApiError::Invalid("Il piano deve iniziare oggi.".into()));
    }
    Ok(())
}

#[derive(Serialize, ToSchema)]
struct PlanResult {
    /// False for a dry run, which only checks the plan.
    applied: bool,
}

#[derive(Deserialize, ToSchema)]
struct AiDietPlan {
    /// Today, in the user's time zone.
    #[schema(value_type = String, format = Date)]
    starts_on: Date,
    target_kcal: i64,
    /// All five meals of each day, starting on Monday.
    week: Vec<Vec<PlannedMeal>>,
    /// Why the plan changes, in Italian. The user sees it.
    reason: String,
    /// Only check the plan, without applying it.
    #[serde(default)]
    dry_run: bool,
}

fn check_diet_plan(plan: &AiDietPlan, limits: &DietLimits) -> Result<(), ApiError> {
    let mut problems = Problems::default();
    problems.check_text("Motivo", &plan.reason, MAX_REASON_LENGTH);
    let DietLimits {
        min_target_kcal: min,
        max_target_kcal: max,
    } = *limits;
    problems.check((min..=max).contains(&plan.target_kcal), || {
        format!("L'obiettivo deve essere tra {min} e {max} kcal.")
    });
    problems.check(plan.week.len() == 7, || {
        "Il piano deve avere sette giorni.".into()
    });
    for (meals, day) in plan.week.iter().zip(WEEKDAYS) {
        let kinds: BTreeSet<_> = meals.iter().map(|m| m.meal).collect();
        problems.check(kinds.len() == 5 && meals.len() == 5, || {
            format!("{day}: servono tutti e cinque i pasti, una volta sola.")
        });
        // Added as decimals, so that absurd numbers cannot overflow.
        let mut kcal = 0.0;
        for meal in meals {
            problems.check_text(day, &meal.name, MAX_TEXT_LENGTH);
            problems.check((1..=MAX_LINES).contains(&meal.items.len()), || {
                format!("{day}: ogni pasto deve avere da 1 a {MAX_LINES} alimenti.")
            });
            for item in &meal.items {
                problems.check_text(day, &item.food, MAX_TEXT_LENGTH);
                problems.check_text(day, &item.amount, MAX_TEXT_LENGTH);
                problems.check((0..=2000).contains(&item.kcal), || {
                    format!("{day}: le calorie di un alimento vanno da 0 a 2000.")
                });
                kcal += item.kcal as f64;
            }
        }
        let target = plan.target_kcal as f64;
        problems.check((kcal - target).abs() <= target * DAY_MARGIN, || {
            format!("{day}: i pasti sommano {kcal} kcal, troppo lontano da {target}.")
        });
    }
    problems.into_result()
}

/// Start a meal plan written by an AI model.
#[utoipa::path(
    post,
    path = "/ai/diet-plan",
    responses((status = 200, body = PlanResult), (status = 422, body = ErrorBody))
)]
async fn create_diet_plan(
    State(state): State<AppState>,
    Json(plan): Json<AiDietPlan>,
) -> Result<Json<PlanResult>, ApiError> {
    check_start(plan.starts_on)?;
    let limits = load_diet_limits(&state.pool).await?.ok_or_else(|| {
        ApiError::Invalid("Prima inserisci il peso, l'obiettivo e i tuoi dati.".into())
    })?;
    check_diet_plan(&plan, &limits)?;
    if !plan.dry_run {
        diet::save_ai_plan(
            &state.pool,
            plan.starts_on,
            plan.target_kcal,
            &plan.week,
            plan.reason.trim(),
        )
        .await?;
    }
    Ok(Json(PlanResult {
        applied: !plan.dry_run,
    }))
}

#[derive(Deserialize, ToSchema)]
struct AiTrainingPlan {
    /// Today, in the user's time zone.
    #[schema(value_type = String, format = Date)]
    starts_on: Date,
    /// One workout or null for each day, starting on Monday.
    week: Vec<Option<Workout>>,
    /// Why the plan changes, in Italian. The user sees it.
    reason: String,
    /// Only check the plan, without applying it.
    #[serde(default)]
    dry_run: bool,
}

fn check_training_plan(plan: &AiTrainingPlan, limits: &TrainingLimits) -> Result<(), ApiError> {
    let mut problems = Problems::default();
    problems.check_text("Motivo", &plan.reason, MAX_REASON_LENGTH);
    problems.check(plan.week.len() == 7, || {
        "Il piano deve avere sette giorni.".into()
    });
    let rest_days = plan.week.iter().filter(|day| day.is_none()).count();
    problems.check(rest_days >= limits.min_rest_days, || {
        "Serve almeno un giorno di riposo.".into()
    });
    problems.check(rest_days < plan.week.len(), || "Il piano è vuoto.".into());
    let mut minutes = 0.0;
    for (workout, day) in plan.week.iter().zip(WEEKDAYS) {
        let Some(workout) = workout else { continue };
        minutes += workout.minutes as f64;
        problems.check_text(day, &workout.name, MAX_TEXT_LENGTH);
        let longest = limits.max_workout_minutes;
        problems.check((1..=longest).contains(&workout.minutes), || {
            format!("{day}: l'attività deve durare da 1 a {longest} minuti.")
        });
        problems.check((1..=MAX_LINES).contains(&workout.steps.len()), || {
            format!("{day}: servono da 1 a {MAX_LINES} istruzioni.")
        });
        for step in &workout.steps {
            problems.check_text(day, step, MAX_TEXT_LENGTH);
        }
    }
    let most = limits.max_week_minutes;
    problems.check(minutes <= most as f64, || {
        format!("La settimana dura {minutes} minuti, il massimo ora è {most}.")
    });
    problems.into_result()
}

/// Start a training plan written by an AI model.
#[utoipa::path(
    post,
    path = "/ai/training-plan",
    responses((status = 200, body = PlanResult), (status = 422, body = ErrorBody))
)]
async fn create_training_plan(
    State(state): State<AppState>,
    Json(plan): Json<AiTrainingPlan>,
) -> Result<Json<PlanResult>, ApiError> {
    check_start(plan.starts_on)?;
    check_training_plan(&plan, &load_training_limits(&state.pool).await?)?;
    if !plan.dry_run {
        training::save_ai_plan(&state.pool, plan.starts_on, &plan.week, plan.reason.trim()).await?;
    }
    Ok(Json(PlanResult {
        applied: !plan.dry_run,
    }))
}
