//! The shopping list for some days of the meal plan.

use std::collections::{BTreeMap, HashMap};

use axum::{Json, extract::State, http::StatusCode};
use jiff::{ToSpan, civil::Date};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    AppState,
    dates::utc_today,
    diet,
    error::{ApiError, ErrorBody, check_range},
};

const MAX_DAYS: i64 = 7;
const MAX_DAYS_AHEAD: i64 = 7;
/// A medium egg without its shell.
const EGG_GRAMS: f64 = 55.0;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(get_shopping, start_shopping))
        .routes(routes!(put_bought))
}

/// A sum of amounts, which are free text in plans written by an AI model.
#[derive(Debug, Default, Deserialize, Serialize)]
struct Amount {
    grams: f64,
    millilitres: f64,
    pieces: f64,
    /// Anything else, such as `1 fetta`, and how many times.
    other: BTreeMap<String, u32>,
}

impl Amount {
    fn add(&mut self, text: &str) {
        let text = text.trim();
        let digits = text
            .find(|c: char| !c.is_ascii_digit() && c != ',' && c != '.')
            .unwrap_or(text.len());
        let (number, unit) = text.split_at(digits);
        let unit = unit.trim().to_lowercase();
        match (parse_number(number), unit.as_str()) {
            (Some(n), "g" | "gr" | "grammi") => self.grams += n,
            (Some(n), "kg") => self.grams += n * 1000.0,
            (Some(n), "ml") => self.millilitres += n,
            (Some(n), "l") => self.millilitres += n * 1000.0,
            (Some(n), "") => self.pieces += n,
            _ => *self.other.entry(text.to_lowercase()).or_default() += 1,
        }
    }

    fn covers(&self, needed: &Self) -> bool {
        let enough = |has: f64, needs: f64| has + 0.5 >= needs;
        enough(self.grams, needed.grams)
            && enough(self.millilitres, needed.millilitres)
            && enough(self.pieces, needed.pieces)
            && needed
                .other
                .iter()
                .all(|(text, times)| self.other.get(text) >= Some(times))
    }

    fn text(&self) -> String {
        let mut parts = Vec::new();
        for (value, unit, large) in [(self.grams, "g", "kg"), (self.millilitres, "ml", "l")] {
            if value >= 1000.0 {
                parts.push(format!("{} {large}", italian(value / 1000.0)));
            } else if value > 0.0 {
                parts.push(format!("{} {unit}", value.round()));
            }
        }
        if self.pieces > 0.0 {
            parts.push(italian(self.pieces));
        }
        parts.extend(self.other.iter().map(|(text, times)| match times {
            1 => text.clone(),
            _ => format!("{times} × {text}"),
        }));
        parts.join(" + ")
    }
}

/// Reads `80`, `1,5`, `1.5` and `1.200`.
fn parse_number(text: &str) -> Option<f64> {
    let thousands = text
        .split_once('.')
        .is_some_and(|(whole, rest)| !whole.starts_with('0') && rest.len() == 3);
    let text = if thousands {
        text.replace('.', "")
    } else {
        text.replace(',', ".")
    };
    text.parse().ok()
}

/// With two decimals at most.
fn italian(value: f64) -> String {
    ((value * 100.0).round() / 100.0)
        .to_string()
        .replace('.', ",")
}

/// Leaves out the portion of one meal, as in `Uova, 2 medie`.
fn shop_name(food: &str) -> &str {
    let food = food.trim();
    match food.rsplit_once(", ") {
        Some((name, portion))
            if portion
                .split_once(' ')
                .is_some_and(|(n, _)| n.parse::<u32>().is_ok()) =>
        {
            name
        }
        _ => food,
    }
}

struct Needed {
    food: String,
    amount: Amount,
}

fn last_day(starts_on: Date, days: i64) -> Date {
    starts_on + (days - 1).days()
}

/// What the meals of these days take, by food in lower case. Logging a meal changes nothing, so that
/// the list stays the same while its days go by.
async fn load_needed(
    pool: &SqlitePool,
    starts_on: Date,
    days: i64,
) -> Result<BTreeMap<String, Needed>, sqlx::Error> {
    let mut needed = BTreeMap::new();
    let menus = diet::load_menus(pool, starts_on, last_day(starts_on, days)).await?;
    for menu in menus.into_iter().flatten() {
        for item in menu.meals.iter().flat_map(|m| &m.dish.items) {
            let food = shop_name(&item.food);
            let Needed { amount, .. } =
                needed.entry(food.to_lowercase()).or_insert_with(|| Needed {
                    food: food.into(),
                    amount: Amount::default(),
                });
            amount.add(&item.amount);
        }
    }
    // Nobody buys eggs by weight.
    if let Some(Needed { amount, .. }) = needed.get_mut("uova") {
        amount.pieces += (std::mem::take(&mut amount.grams) / EGG_GRAMS).ceil();
    }
    Ok(needed)
}

#[derive(Serialize, ToSchema)]
struct ShoppingItem {
    food: String,
    /// The total for all the days, such as `1,2 kg`.
    amount: String,
    bought: bool,
}

#[derive(Serialize, ToSchema)]
struct ShoppingList {
    #[schema(value_type = String, format = Date)]
    starts_on: Date,
    #[schema(value_type = String, format = Date)]
    ends_on: Date,
    /// In alphabetical order.
    items: Vec<ShoppingItem>,
}

#[derive(Serialize, ToSchema)]
struct Shopping {
    has_plan: bool,
    /// Missing until the first list is started.
    list: Option<ShoppingList>,
}

async fn load_period(pool: &SqlitePool) -> anyhow::Result<Option<(Date, i64)>> {
    let row: Option<(String, i64)> = sqlx::query_as("SELECT starts_on, days FROM shopping_list")
        .fetch_optional(pool)
        .await?;
    Ok(match row {
        Some((starts_on, days)) => Some((starts_on.parse()?, days)),
        None => None,
    })
}

/// Get the shopping list. It follows the meal plan and its swaps.
#[utoipa::path(get, path = "/diet/shopping", responses((status = 200, body = Shopping)))]
async fn get_shopping(State(state): State<AppState>) -> Result<Json<Shopping>, ApiError> {
    let pool = &state.pool;
    let has_plan = diet::load_latest_plan(pool).await?.is_some();
    let Some((starts_on, days)) = load_period(pool).await? else {
        return Ok(Json(Shopping {
            has_plan,
            list: None,
        }));
    };
    let mut bought = HashMap::new();
    let rows: Vec<(String, String)> = sqlx::query_as("SELECT food, amount FROM shopping_bought")
        .fetch_all(pool)
        .await?;
    for (food, amount) in rows {
        bought.insert(food, serde_json::from_str::<Amount>(&amount)?);
    }
    let items = load_needed(pool, starts_on, days)
        .await?
        .into_iter()
        .map(|(key, Needed { food, amount })| ShoppingItem {
            food,
            amount: amount.text(),
            bought: bought.get(&key).is_some_and(|has| has.covers(&amount)),
        })
        .collect();
    Ok(Json(Shopping {
        has_plan,
        list: Some(ShoppingList {
            starts_on,
            ends_on: last_day(starts_on, days),
            items,
        }),
    }))
}

#[derive(Deserialize, ToSchema)]
struct NewShoppingList {
    /// From today up to a week ahead.
    #[schema(value_type = String, format = Date)]
    starts_on: Date,
    /// How many days to buy food for, from 1 to 7.
    days: i64,
}

/// Start a new shopping list, with nothing ticked off.
#[utoipa::path(
    put,
    path = "/diet/shopping",
    responses((status = 204), (status = 422, body = ErrorBody))
)]
async fn start_shopping(
    State(state): State<AppState>,
    Json(NewShoppingList { starts_on, days }): Json<NewShoppingList>,
) -> Result<StatusCode, ApiError> {
    check_range("Giorni", days as f64, 1.0, MAX_DAYS as f64, "giorni")?;
    // The user's day can be one away from the day in UTC.
    let utc = utc_today();
    if !(utc - 1.day()..=utc + (MAX_DAYS_AHEAD + 1).days()).contains(&starts_on) {
        return Err(ApiError::Invalid(
            "La lista può iniziare da oggi fino a una settimana dopo.".into(),
        ));
    }
    if load_needed(&state.pool, starts_on, days).await?.is_empty() {
        return Err(ApiError::Invalid("Prima inizia un piano pasti.".into()));
    }
    let mut transaction = state.pool.begin().await?;
    sqlx::query(
        "INSERT INTO shopping_list (id, starts_on, days) VALUES (1, ?, ?) \
         ON CONFLICT (id) DO UPDATE SET starts_on = excluded.starts_on, days = excluded.days",
    )
    .bind(starts_on.to_string())
    .bind(days)
    .execute(&mut *transaction)
    .await?;
    sqlx::query("DELETE FROM shopping_bought")
        .execute(&mut *transaction)
        .await?;
    transaction.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize, ToSchema)]
struct Bought {
    /// As written in the list.
    food: String,
    bought: bool,
}

/// Tick something off the shopping list, or put it back.
#[utoipa::path(
    put,
    path = "/diet/shopping/bought",
    responses((status = 204), (status = 422, body = ErrorBody))
)]
async fn put_bought(
    State(state): State<AppState>,
    Json(Bought { food, bought }): Json<Bought>,
) -> Result<StatusCode, ApiError> {
    let pool = &state.pool;
    let key = food.to_lowercase();
    if !bought {
        sqlx::query("DELETE FROM shopping_bought WHERE food = ?")
            .bind(key)
            .execute(pool)
            .await?;
        return Ok(StatusCode::NO_CONTENT);
    }
    let needed = match load_period(pool).await? {
        Some((starts_on, days)) => load_needed(pool, starts_on, days).await?.remove(&key),
        None => None,
    };
    let Needed { amount, .. } =
        needed.ok_or_else(|| ApiError::Invalid("Questo cibo non è più nella lista.".into()))?;
    sqlx::query(
        "INSERT INTO shopping_bought (food, amount) VALUES (?, ?) \
         ON CONFLICT (food) DO UPDATE SET amount = excluded.amount",
    )
    .bind(key)
    .bind(serde_json::to_string(&amount)?)
    .execute(pool)
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sum(amounts: &[&str]) -> Amount {
        let mut sum = Amount::default();
        for amount in amounts {
            sum.add(amount);
        }
        sum
    }

    #[test]
    fn amounts_add_up() {
        for (amounts, expected) in [
            (&["80 g", "75g"][..], "155 g"),
            (&["800 g", "0,45 kg"], "1,25 kg"),
            (&["1.200 g"], "1,2 kg"),
            (&["1.5 l", "200 ml"], "1,7 l"),
            (&["2", "1"], "3"),
            (&["1 fetta", "1 Fetta", "50 g"], "50 g + 2 × 1 fetta"),
            (&["1/2 cipolla", "80-100 g"], "1/2 cipolla + 80-100 g"),
            (&["q.b."], "q.b."),
        ] {
            assert_eq!(sum(amounts).text(), expected);
        }
    }

    #[test]
    fn a_tick_covers_the_same_or_less() {
        let bought = sum(&["200 g", "1 fetta"]);
        assert!(bought.covers(&sum(&["200 g", "1 fetta"])));
        assert!(bought.covers(&sum(&["150 g"])));
        assert!(!bought.covers(&sum(&["250 g"])));
        assert!(!bought.covers(&sum(&["1 fetta", "1 fetta"])));
        assert!(!bought.covers(&sum(&["2"])));
    }

    #[test]
    fn names_lose_the_portion_of_a_meal() {
        for (food, expected) in [
            ("Uova, 2 medie", "Uova"),
            ("Olio d'oliva, 1 cucchiaio", "Olio d'oliva"),
            ("Salmone, fresco o surgelato", "Salmone, fresco o surgelato"),
            ("Latte, 1,5% di grassi", "Latte, 1,5% di grassi"),
        ] {
            assert_eq!(shop_name(food), expected);
        }
    }
}
