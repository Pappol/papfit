//! Daily energy needs, the weekly meal plan, and what was actually eaten.

use std::collections::BTreeMap;

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use sqlx::{AssertSqlSafe, SqlitePool};
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    AppState,
    error::{ApiError, ErrorBody},
    standard_diet,
    weight::{self, check_not_future, check_range, utc_today},
};

/// About 0.5 kg a week, because a kg of body weight holds roughly 7,700 kcal.
const DEFICIT_KCAL: f64 = 550.0;
const MAX_NAME_LENGTH: usize = 100;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(put_body))
        .routes(routes!(get_plan))
        .routes(routes!(create_standard_plan))
        .routes(routes!(undo_plan))
        .routes(routes!(get_day))
        .routes(routes!(put_meal, delete_meal))
        .routes(routes!(add_extra))
        .routes(routes!(delete_extra))
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize, ToSchema, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(rename_all = "snake_case")]
pub enum Sex {
    Female,
    Male,
}

impl Sex {
    /// No plan goes below this without a doctor.
    pub fn lowest_kcal(self) -> i64 {
        match self {
            Self::Female => 1200,
            Self::Male => 1500,
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize, ToSchema, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(rename_all = "snake_case")]
pub enum Activity {
    /// Mostly sitting.
    Low,
    /// Some walking, or light exercise one to three days a week.
    Light,
    /// On the feet most of the day, or exercise three to five days a week.
    Moderate,
}

impl Activity {
    /// How much more energy a day takes than complete rest.
    fn factor(self) -> f64 {
        match self {
            Self::Low => 1.2,
            Self::Light => 1.375,
            Self::Moderate => 1.55,
        }
    }
}

/// What the energy needs depend on, besides weight and height.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, ToSchema, sqlx::FromRow)]
pub struct Body {
    pub sex: Sex,
    birth_year: i16,
    activity: Activity,
}

#[derive(Debug, PartialEq, Eq, Serialize, ToSchema)]
pub struct Needs {
    /// Estimated energy to stay at the current weight.
    pub maintenance_kcal: i64,
    /// What to eat to lose weight at a moderate pace.
    pub target_kcal: i64,
}

fn needs(body: Body, age: f64, height_cm: f64, kg: f64, target_kg: f64) -> Needs {
    // Mifflin-St Jeor.
    let constant = match body.sex {
        Sex::Female => -161.0,
        Sex::Male => 5.0,
    };
    let lowest = body.sex.lowest_kcal() as f64;
    let resting = 10.0 * kg + 6.25 * height_cm - 5.0 * age + constant;
    let maintenance = resting * body.activity.factor();
    let target = if kg > target_kg {
        // Someone who needs very little should not be told to eat more than that.
        (maintenance - DEFICIT_KCAL).max(lowest).min(maintenance)
    } else {
        maintenance
    };
    let round = |kcal: f64| (kcal / 10.0).round() as i64 * 10;
    Needs {
        maintenance_kcal: round(maintenance),
        target_kcal: round(target),
    }
}

pub async fn load_body(pool: &SqlitePool) -> Result<Option<Body>, sqlx::Error> {
    sqlx::query_as("SELECT sex, birth_year, activity FROM body")
        .fetch_optional(pool)
        .await
}

/// Missing until the body details, a weight and a goal are entered.
pub async fn load_needs(pool: &SqlitePool) -> Result<Option<Needs>, sqlx::Error> {
    let body = load_body(pool).await?;
    let goal = weight::load_goal(pool).await?;
    let kg = weight::latest_trend(pool).await?;
    let (Some(body), Some(goal), Some(kg)) = (body, goal, kg) else {
        return Ok(None);
    };
    let age = utc_today().year() - body.birth_year;
    Ok(Some(needs(
        body,
        age.into(),
        goal.height_cm,
        kg,
        goal.target_kg,
    )))
}

/// Set the details that daily energy needs depend on.
#[utoipa::path(
    put,
    path = "/body",
    responses((status = 204), (status = 422, body = ErrorBody))
)]
async fn put_body(
    State(state): State<AppState>,
    Json(body): Json<Body>,
) -> Result<StatusCode, ApiError> {
    let year = utc_today().year();
    if !(year - 100..=year).contains(&body.birth_year) {
        return Err(ApiError::Invalid(
            "Inserisci il tuo anno di nascita.".into(),
        ));
    }
    if year - body.birth_year < 18 {
        return Err(ApiError::Invalid(
            "Il calcolo vale solo per gli adulti.".into(),
        ));
    }
    sqlx::query(
        "INSERT INTO body (id, sex, birth_year, activity) VALUES (1, ?, ?, ?) \
         ON CONFLICT (id) DO UPDATE SET \
         sex = excluded.sex, birth_year = excluded.birth_year, activity = excluded.activity",
    )
    .bind(body.sex)
    .bind(body.birth_year)
    .bind(body.activity)
    .execute(&state.pool)
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The meals of a day, in the order they are eaten.
#[derive(
    Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord, Serialize, ToSchema, sqlx::Type,
)]
#[serde(rename_all = "snake_case")]
#[sqlx(rename_all = "snake_case")]
pub enum Meal {
    Breakfast,
    MorningSnack,
    Lunch,
    AfternoonSnack,
    Dinner,
}

#[derive(Clone, Debug, Deserialize, Serialize, ToSchema)]
pub struct Item {
    pub food: String,
    /// Such as `80 g`.
    pub amount: String,
    pub kcal: i64,
}

#[derive(Clone, Debug, Deserialize, Serialize, ToSchema)]
pub struct PlannedMeal {
    pub meal: Meal,
    pub name: String,
    pub items: Vec<Item>,
}

impl PlannedMeal {
    pub fn kcal(&self) -> i64 {
        self.items.iter().map(|item| item.kcal).sum()
    }
}

#[derive(Serialize, ToSchema, sqlx::FromRow)]
pub struct Plan {
    #[schema(format = Date)]
    starts_on: String,
    pub target_kcal: i64,
    /// The meals of each day, starting on Monday.
    #[sqlx(json)]
    week: Vec<Vec<PlannedMeal>>,
    /// Why an AI model wrote this plan. Missing for the standard plan.
    reason: Option<String>,
    /// Whether the plan before this one can be brought back.
    can_undo: bool,
}

const PLAN_QUERY: &str =
    "SELECT starts_on, target_kcal, week, reason, undo_id IS NOT NULL AS can_undo FROM diet_plan";

impl Plan {
    fn into_meals_of(mut self, day: Date) -> Vec<PlannedMeal> {
        let index = day.weekday().to_monday_zero_offset() as usize;
        if index < self.week.len() {
            self.week.swap_remove(index)
        } else {
            Vec::new()
        }
    }
}

async fn load_plan_for(pool: &SqlitePool, day: Date) -> Result<Option<Plan>, sqlx::Error> {
    sqlx::query_as(AssertSqlSafe(format!(
        "{PLAN_QUERY} WHERE starts_on <= ? ORDER BY id DESC LIMIT 1"
    )))
    .bind(day.to_string())
    .fetch_optional(pool)
    .await
}

pub async fn load_latest_plan(pool: &SqlitePool) -> Result<Option<Plan>, sqlx::Error> {
    sqlx::query_as(AssertSqlSafe(format!(
        "{PLAN_QUERY} ORDER BY id DESC LIMIT 1"
    )))
    .fetch_optional(pool)
    .await
}

/// Saves a plan written by an AI model, which can be undone.
pub async fn save_ai_plan(
    pool: &SqlitePool,
    starts_on: Date,
    target_kcal: i64,
    week: &[Vec<PlannedMeal>],
    reason: &str,
) -> anyhow::Result<()> {
    sqlx::query(
        "INSERT INTO diet_plan (starts_on, target_kcal, week, reason, undo_id) \
         VALUES (?, ?, ?, ?, (SELECT max(id) FROM diet_plan))",
    )
    .bind(starts_on.to_string())
    .bind(target_kcal)
    .bind(serde_json::to_string(week)?)
    .bind(reason)
    .execute(pool)
    .await?;
    Ok(())
}

#[derive(Serialize, ToSchema)]
struct DietPlan {
    body: Option<Body>,
    /// Calculated from the latest weight. Missing until there is a weight, a goal and body details.
    needs: Option<Needs>,
    plan: Option<Plan>,
}

/// Get the current meal plan and today's energy needs.
#[utoipa::path(get, path = "/diet/plan", responses((status = 200, body = DietPlan)))]
async fn get_plan(State(state): State<AppState>) -> Result<Json<DietPlan>, ApiError> {
    Ok(Json(DietPlan {
        body: load_body(&state.pool).await?,
        needs: load_needs(&state.pool).await?,
        plan: load_latest_plan(&state.pool).await?,
    }))
}

#[derive(Deserialize, ToSchema)]
pub struct PlanStart {
    /// Today, in the user's time zone.
    #[schema(value_type = String, format = Date)]
    pub starts_on: Date,
}

/// Bring back the plan before the newest one. The plan that is undone keeps its days.
#[utoipa::path(
    post,
    path = "/diet/plan/undo",
    responses((status = 204), (status = 422, body = ErrorBody))
)]
async fn undo_plan(
    State(state): State<AppState>,
    Json(PlanStart { starts_on }): Json<PlanStart>,
) -> Result<StatusCode, ApiError> {
    check_not_future(starts_on)?;
    let inserted = sqlx::query(
        "INSERT INTO diet_plan (starts_on, target_kcal, week, reason, undo_id) \
         SELECT ?, target_kcal, week, reason, undo_id FROM diet_plan \
         WHERE id = (SELECT undo_id FROM diet_plan ORDER BY id DESC LIMIT 1)",
    )
    .bind(starts_on.to_string())
    .execute(&state.pool)
    .await?;
    if inserted.rows_affected() == 0 {
        return Err(ApiError::Invalid("Non c'è un piano precedente.".into()));
    }
    Ok(StatusCode::NO_CONTENT)
}

/// Start the standard week, with portions that fit the current energy needs.
#[utoipa::path(
    post,
    path = "/diet/plan/standard",
    responses((status = 204), (status = 422, body = ErrorBody))
)]
async fn create_standard_plan(
    State(state): State<AppState>,
    Json(PlanStart { starts_on }): Json<PlanStart>,
) -> Result<StatusCode, ApiError> {
    check_not_future(starts_on)?;
    let needs = load_needs(&state.pool).await?.ok_or_else(|| {
        ApiError::Invalid("Prima inserisci il peso, l'obiettivo e i tuoi dati.".into())
    })?;
    let week = serde_json::to_string(&standard_diet::week(needs.target_kcal))?;
    sqlx::query("INSERT INTO diet_plan (starts_on, target_kcal, week) VALUES (?, ?, ?)")
        .bind(starts_on.to_string())
        .bind(needs.target_kcal)
        .bind(week)
        .execute(&state.pool)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize, ToSchema, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(rename_all = "snake_case")]
pub enum Status {
    /// Eaten as planned.
    Eaten,
    Skipped,
}

#[derive(sqlx::FromRow)]
struct LoggedMeal {
    status: Status,
    #[sqlx(json)]
    planned: PlannedMeal,
}

async fn load_logged_meals(pool: &SqlitePool, day: Date) -> Result<Vec<LoggedMeal>, sqlx::Error> {
    sqlx::query_as("SELECT status, planned FROM meal_log WHERE day = ?")
        .bind(day.to_string())
        .fetch_all(pool)
        .await
}

/// Whether every planned meal of a day is ticked off or skipped. True without a plan.
pub async fn is_day_logged(pool: &SqlitePool, day: Date) -> Result<bool, sqlx::Error> {
    let Some(plan) = load_plan_for(pool, day).await? else {
        return Ok(true);
    };
    let logged = load_logged_meals(pool, day).await?;
    Ok(plan
        .into_meals_of(day)
        .iter()
        .all(|planned| logged.iter().any(|l| l.planned.meal == planned.meal)))
}

#[derive(Serialize, ToSchema)]
pub struct DayMeal {
    #[serde(flatten)]
    pub planned: PlannedMeal,
    pub kcal: i64,
    /// Missing until the meal is logged.
    pub status: Option<Status>,
}

#[derive(Serialize, ToSchema, sqlx::FromRow)]
pub struct Extra {
    id: i64,
    name: Option<String>,
    pub kcal: i64,
}

#[derive(Serialize, ToSchema)]
pub struct Day {
    /// Missing on days before the first plan.
    pub target_kcal: Option<i64>,
    /// Meals eaten and extras. Meals that are only planned do not count.
    pub eaten_kcal: i64,
    pub meals: Vec<DayMeal>,
    pub extras: Vec<Extra>,
}

impl Day {
    /// How many meals were eaten and how many were skipped.
    pub fn count_logged(&self) -> (usize, usize) {
        let count = |status| {
            self.meals
                .iter()
                .filter(|m| m.status == Some(status))
                .count()
        };
        (count(Status::Eaten), count(Status::Skipped))
    }
}

pub async fn load_day(pool: &SqlitePool, day: Date) -> Result<Day, sqlx::Error> {
    let plan = load_plan_for(pool, day).await?;
    let target_kcal = plan.as_ref().map(|p| p.target_kcal);
    let planned = plan.map(|p| p.into_meals_of(day)).unwrap_or_default();

    let mut meals: BTreeMap<Meal, (PlannedMeal, Option<Status>)> =
        planned.into_iter().map(|p| (p.meal, (p, None))).collect();
    for LoggedMeal { status, planned } in load_logged_meals(pool, day).await? {
        meals.insert(planned.meal, (planned, Some(status)));
    }
    let meals: Vec<_> = meals
        .into_values()
        .map(|(planned, status)| DayMeal {
            kcal: planned.kcal(),
            planned,
            status,
        })
        .collect();
    let extras: Vec<Extra> =
        sqlx::query_as("SELECT id, name, kcal FROM extra WHERE day = ? ORDER BY id")
            .bind(day.to_string())
            .fetch_all(pool)
            .await?;

    let eaten = meals.iter().filter(|m| m.status == Some(Status::Eaten));
    Ok(Day {
        target_kcal,
        eaten_kcal: eaten.map(|m| m.kcal).sum::<i64>() + extras.iter().map(|e| e.kcal).sum::<i64>(),
        meals,
        extras,
    })
}

/// Get the planned meals of a day and what was eaten.
#[utoipa::path(
    get,
    path = "/diet/days/{day}",
    params(("day" = String, Path, format = Date)),
    responses((status = 200, body = Day))
)]
async fn get_day(
    State(state): State<AppState>,
    Path(day): Path<Date>,
) -> Result<Json<Day>, ApiError> {
    Ok(Json(load_day(&state.pool, day).await?))
}

#[derive(Deserialize, ToSchema)]
struct NewStatus {
    status: Status,
}

/// Log a planned meal as eaten or skipped.
#[utoipa::path(
    put,
    path = "/diet/days/{day}/meals/{meal}",
    params(("day" = String, Path, format = Date), ("meal" = Meal, Path)),
    responses((status = 204), (status = 422, body = ErrorBody))
)]
async fn put_meal(
    State(state): State<AppState>,
    Path((day, meal)): Path<(Date, Meal)>,
    Json(NewStatus { status }): Json<NewStatus>,
) -> Result<StatusCode, ApiError> {
    check_not_future(day)?;
    let updated = sqlx::query("UPDATE meal_log SET status = ? WHERE day = ? AND meal = ?")
        .bind(status)
        .bind(day.to_string())
        .bind(meal)
        .execute(&state.pool)
        .await?;
    if updated.rows_affected() > 0 {
        return Ok(StatusCode::NO_CONTENT);
    }
    let planned = load_plan_for(&state.pool, day)
        .await?
        .and_then(|p| p.into_meals_of(day).into_iter().find(|p| p.meal == meal))
        .ok_or_else(|| ApiError::Invalid("Questo pasto non è nel piano di quel giorno.".into()))?;
    sqlx::query(
        "INSERT INTO meal_log (day, meal, status, planned) VALUES (?, ?, ?, ?) \
         ON CONFLICT (day, meal) DO UPDATE SET status = excluded.status",
    )
    .bind(day.to_string())
    .bind(meal)
    .bind(status)
    .bind(serde_json::to_string(&planned)?)
    .execute(&state.pool)
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Remove the log of a meal, so that it is only planned again.
#[utoipa::path(
    delete,
    path = "/diet/days/{day}/meals/{meal}",
    params(("day" = String, Path, format = Date), ("meal" = Meal, Path)),
    responses((status = 204))
)]
async fn delete_meal(
    State(state): State<AppState>,
    Path((day, meal)): Path<(Date, Meal)>,
) -> Result<StatusCode, ApiError> {
    sqlx::query("DELETE FROM meal_log WHERE day = ? AND meal = ?")
        .bind(day.to_string())
        .bind(meal)
        .execute(&state.pool)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize, ToSchema)]
struct NewExtra {
    name: Option<String>,
    kcal: i64,
}

/// Add something eaten outside the plan.
#[utoipa::path(
    post,
    path = "/diet/days/{day}/extras",
    params(("day" = String, Path, format = Date)),
    responses((status = 204), (status = 422, body = ErrorBody))
)]
async fn add_extra(
    State(state): State<AppState>,
    Path(day): Path<Date>,
    Json(NewExtra { name, kcal }): Json<NewExtra>,
) -> Result<StatusCode, ApiError> {
    check_not_future(day)?;
    check_range("Calorie", kcal as f64, 1.0, 5000.0, "kcal")?;
    let name = name.map(|n| n.trim().to_owned()).filter(|n| !n.is_empty());
    if name
        .as_ref()
        .is_some_and(|n| n.chars().count() > MAX_NAME_LENGTH)
    {
        return Err(ApiError::Invalid("Usa un nome più corto.".into()));
    }
    sqlx::query("INSERT INTO extra (day, name, kcal) VALUES (?, ?, ?)")
        .bind(day.to_string())
        .bind(name)
        .bind(kcal)
        .execute(&state.pool)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Remove something eaten outside the plan.
#[utoipa::path(
    delete,
    path = "/diet/extras/{id}",
    params(("id" = i64, Path)),
    responses((status = 204))
)]
async fn delete_extra(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    sqlx::query("DELETE FROM extra WHERE id = ?")
        .bind(id)
        .execute(&state.pool)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body(sex: Sex, activity: Activity) -> Body {
        Body {
            sex,
            birth_year: 1986,
            activity,
        }
    }

    fn assert_needs(actual: Needs, maintenance_kcal: i64, target_kcal: i64) {
        let expected = Needs {
            maintenance_kcal,
            target_kcal,
        };
        assert_eq!(actual, expected);
    }

    #[test]
    fn needs_follow_mifflin_st_jeor() {
        // At rest: 1000 + 1125 - 200 + 5 = 1930 kcal.
        let man = body(Sex::Male, Activity::Light);
        assert_needs(needs(man, 40.0, 180.0, 100.0, 80.0), 2650, 2100);
        // At rest: 800 + 1000 - 200 - 161 = 1439 kcal.
        let woman = body(Sex::Female, Activity::Moderate);
        assert_needs(needs(woman, 40.0, 160.0, 80.0, 60.0), 2230, 1680);
    }

    #[test]
    fn the_target_has_a_floor() {
        let woman = body(Sex::Female, Activity::Low);
        assert_needs(needs(woman, 40.0, 160.0, 65.0, 60.0), 1550, 1200);
        let man = body(Sex::Male, Activity::Low);
        assert_needs(needs(man, 60.0, 165.0, 65.0, 60.0), 1660, 1500);
        // Needing less than the floor is no reason to eat more.
        assert_needs(needs(woman, 90.0, 145.0, 45.0, 40.0), 890, 890);
    }

    #[test]
    fn at_the_goal_there_is_no_deficit() {
        let man = body(Sex::Male, Activity::Light);
        assert_needs(needs(man, 40.0, 180.0, 80.0, 80.0), 2380, 2380);
    }
}
