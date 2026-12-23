//! Replacing a planned meal on one day with a dish of similar calories.

use std::collections::HashSet;

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use jiff::{ToSpan, civil::Date};
use serde::Deserialize;
use sqlx::SqlitePool;
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    AppState,
    diet::{self, Meal, PlannedMeal},
    error::{ApiError, ErrorBody},
    standard_diet,
    weight::utc_today,
};

/// How much the calories of a dish can differ from the planned one: a share of it, or this many kcal
/// for snacks. Always compared with the plan, so that several swaps in a row cannot add up.
const MARGIN: f64 = 0.05;
const MIN_MARGIN_KCAL: f64 = 25.0;
/// Enough for the longest shopping list.
const MAX_DAYS_AHEAD: i64 = 14;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(get_alternatives))
        .routes(routes!(put_swap, delete_swap))
}

struct Choice {
    plan_id: i64,
    /// Dishes of the plan first, because their food is more likely to be at home.
    dishes: Vec<PlannedMeal>,
}

async fn load_choice(pool: &SqlitePool, day: Date, meal: Meal) -> Result<Choice, ApiError> {
    let not_planned = || ApiError::Invalid("Questo pasto non è nel piano di quel giorno.".into());
    let plan = diet::load_plan_for(pool, day)
        .await?
        .ok_or_else(not_planned)?;
    let planned = plan
        .meals_of(day)
        .iter()
        .find(|p| p.meal == meal)
        .ok_or_else(not_planned)?;
    let kcal = planned.kcal();
    let margin = (kcal as f64 * MARGIN).max(MIN_MARGIN_KCAL);

    // Neither the planned dish nor anything else on the menu that day.
    let today = diet::load_day(pool, day).await?;
    let mut seen: HashSet<String> = today
        .meals
        .iter()
        .map(|m| m.planned.name.to_lowercase())
        .chain([planned.name.to_lowercase()])
        .collect();
    let from_plan = plan.week.iter().flatten().filter(|p| p.meal.is_like(meal));
    let dishes = from_plan
        .cloned()
        .chain(standard_diet::dishes(meal, kcal))
        .filter(|dish| (dish.kcal() - kcal).abs() as f64 <= margin)
        .filter(|dish| seen.insert(dish.name.to_lowercase()))
        .map(|dish| PlannedMeal { meal, ..dish })
        .collect();
    Ok(Choice {
        plan_id: plan.id,
        dishes,
    })
}

/// Get dishes with about the same calories as a planned meal.
#[utoipa::path(
    get,
    path = "/diet/days/{day}/meals/{meal}/alternatives",
    params(("day" = String, Path, format = Date), ("meal" = Meal, Path)),
    responses((status = 200, body = Vec<PlannedMeal>), (status = 422, body = ErrorBody))
)]
async fn get_alternatives(
    State(state): State<AppState>,
    Path((day, meal)): Path<(Date, Meal)>,
) -> Result<Json<Vec<PlannedMeal>>, ApiError> {
    Ok(Json(load_choice(&state.pool, day, meal).await?.dishes))
}

/// A logged meal says what was eaten, so it has to be opened again first.
async fn check_not_logged(pool: &SqlitePool, day: Date, meal: Meal) -> Result<(), ApiError> {
    if diet::is_meal_logged(pool, day, meal).await? {
        return Err(ApiError::Invalid(
            "Questo pasto è già segnato. Togli prima il segno.".into(),
        ));
    }
    Ok(())
}

#[derive(Deserialize, ToSchema)]
struct NewDish {
    /// The name of one of the alternatives.
    name: String,
}

/// Replace a planned meal on one day with one of its alternatives.
#[utoipa::path(
    put,
    path = "/diet/days/{day}/meals/{meal}/swap",
    params(("day" = String, Path, format = Date), ("meal" = Meal, Path)),
    responses((status = 204), (status = 422, body = ErrorBody))
)]
async fn put_swap(
    State(state): State<AppState>,
    Path((day, meal)): Path<(Date, Meal)>,
    Json(NewDish { name }): Json<NewDish>,
) -> Result<StatusCode, ApiError> {
    if day > utc_today() + MAX_DAYS_AHEAD.days() {
        return Err(ApiError::Invalid(
            "Puoi cambiare i pasti delle prossime due settimane.".into(),
        ));
    }
    check_not_logged(&state.pool, day, meal).await?;
    let Choice { plan_id, dishes } = load_choice(&state.pool, day, meal).await?;
    let dish = dishes
        .iter()
        .find(|dish| dish.name == name)
        .ok_or_else(|| ApiError::Invalid("Questo piatto non è tra le alternative.".into()))?;
    sqlx::query(
        "INSERT INTO meal_swap (day, meal, plan_id, dish) VALUES (?, ?, ?, ?) \
         ON CONFLICT (day, meal) DO UPDATE SET plan_id = excluded.plan_id, dish = excluded.dish",
    )
    .bind(day.to_string())
    .bind(meal)
    .bind(plan_id)
    .bind(serde_json::to_string(dish)?)
    .execute(&state.pool)
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Go back to the dish of the plan.
#[utoipa::path(
    delete,
    path = "/diet/days/{day}/meals/{meal}/swap",
    params(("day" = String, Path, format = Date), ("meal" = Meal, Path)),
    responses((status = 204), (status = 422, body = ErrorBody))
)]
async fn delete_swap(
    State(state): State<AppState>,
    Path((day, meal)): Path<(Date, Meal)>,
) -> Result<StatusCode, ApiError> {
    check_not_logged(&state.pool, day, meal).await?;
    sqlx::query("DELETE FROM meal_swap WHERE day = ? AND meal = ?")
        .bind(day.to_string())
        .bind(meal)
        .execute(&state.pool)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
