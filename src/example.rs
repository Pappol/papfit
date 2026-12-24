//! Made-up data to try the app with.
//!
//! It lives in a second database in memory. While it is on, the API answers from that one, so the
//! user's own data is never read or changed. It ends with the server, or when the user turns it off.

use std::sync::{Arc, RwLock};

use anyhow::{Context, Result, ensure};
use axum::{
    Json, Router,
    body::Body,
    extract::{Request, State},
    http::{HeaderValue, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use jiff::{ToSpan, civil::Date};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::{
    SqlitePool,
    sqlite::{SqliteConnectOptions, SqlitePoolOptions},
};
use tower::ServiceExt;
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    AppState, api, db, diet,
    error::{ApiError, ErrorBody},
    standard_diet,
    training::monday_of,
    weight::utc_today,
};

/// Tells which data an answer comes from: `own` or `example`. A program that sends it back with a
/// change is refused if the data was switched in the meantime.
const HEADER: &str = "papfit-data";
/// These always use the user's own database, so that real reminders keep working.
const ALWAYS_OWN: [&str; 3] = ["/api/v1/health", "/api/v1/example", "/api/v1/notifications"];

/// The API on top of the example data, while it is on.
#[derive(Clone, Default)]
pub struct Example(Arc<RwLock<Option<Router>>>);

impl Example {
    fn get(&self) -> Option<Router> {
        self.0.read().expect("no thread panics here").clone()
    }

    fn set(&self, api: Option<Router>) {
        *self.0.write().expect("no thread panics here") = api;
    }
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(start, stop))
}

/// Answers requests about the user's data from the example data while that is on.
pub async fn choose_data(
    State(example): State<Example>,
    mut request: Request,
    next: Next,
) -> Response {
    let path = request.uri().path();
    if !path.starts_with("/api/v1/") {
        return next.run(request).await;
    }
    let always_own = ALWAYS_OWN.iter().any(|own| path.starts_with(own));
    let example = example.get();
    let source = HeaderValue::from_static(if example.is_some() { "example" } else { "own" });

    let expected = request.headers().get(HEADER);
    let switched = expected.is_some_and(|expected| expected != source);
    let mut response = if switched && !always_own && !request.method().is_safe() {
        let error = "I dati sono cambiati nel frattempo. Ricarica la pagina.";
        (StatusCode::CONFLICT, Json(json!({ "error": error }))).into_response()
    } else {
        match example {
            Some(api) if !always_own => {
                // The path parameters found so far would be added to those of the other router.
                request.extensions_mut().clear();
                // On its own task it finishes even if the page is closed. A cancelled query can close
                // the only connection, and the data would be gone with it.
                match tokio::spawn(api.oneshot(request)).await {
                    Ok(response) => response.into_response(),
                    Err(error) => ApiError::from(anyhow::Error::from(error)).into_response(),
                }
            }
            _ => next.run(request).await,
        }
    };
    response.headers_mut().insert(HEADER, source);
    response
}

#[derive(Deserialize, ToSchema)]
struct ExampleStart {
    /// Today, in the user's time zone. The example data ends on this day.
    #[schema(value_type = String, format = Date)]
    today: Date,
}

/// Switch to example data, or start it again from scratch. The user's own data stays as it is.
#[utoipa::path(
    post,
    path = "/example",
    responses((status = 204), (status = 422, body = ErrorBody))
)]
async fn start(
    State(state): State<AppState>,
    Json(ExampleStart { today }): Json<ExampleStart>,
) -> Result<StatusCode, ApiError> {
    let utc = utc_today();
    if !(utc - 1.day()..=utc + 1.day()).contains(&today) {
        return Err(ApiError::Invalid(
            "Controlla la data di questo dispositivo.".into(),
        ));
    }
    let pool = open_in_memory().await?;
    let api = api::router(AppState {
        pool: pool.clone(),
        backup_dir: state.backup_dir,
        example: Example::default(),
    });
    fill(&api, &pool, today).await?;
    state.example.set(Some(api));
    Ok(StatusCode::NO_CONTENT)
}

/// Discard the example data and go back to the user's own.
#[utoipa::path(delete, path = "/example", responses((status = 204)))]
async fn stop(State(state): State<AppState>) -> StatusCode {
    state.example.set(None);
    StatusCode::NO_CONTENT
}

async fn open_in_memory() -> Result<SqlitePool> {
    // Each connection to an in-memory database gets its own, so there is only one, kept forever.
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .idle_timeout(None)
        .max_lifetime(None)
        .connect_with(SqliteConnectOptions::new().in_memory(true))
        .await?;
    db::MIGRATOR.run(&pool).await?;
    Ok(pool)
}

const WEEKS: i64 = 12;
/// In this week nothing was entered, to show what a gap looks like.
const EMPTY_WEEK: i64 = 5;
/// The week in which the AI review changed the meal plan.
const REVIEW_WEEK: i64 = 10;
/// The weeks in which a new training level started.
const LEVEL_WEEKS: [i64; 3] = [0, 4, 8];

const START_KG: f64 = 92.0;
const KG_PER_DAY: f64 = 0.075;
const SCALE_NOISE: [f64; 7] = [0.0, 0.5, -0.3, 0.2, -0.6, 0.4, -0.1];
const SLEEP_MINUTES: [i64; 9] = [435, 460, 380, 450, 425, 330, 495, 440, 405];
const EXTRAS: [(&str, i64); 6] = [
    ("Gelato", 250),
    ("Birra media", 200),
    ("Cena fuori con amici", 900),
    ("Cioccolato fondente", 120),
    ("Aperitivo", 350),
    ("", 150),
];
const SESSIONS: [(&str, i64); 4] = [
    ("cycling", 45),
    ("swimming", 40),
    ("running", 20),
    ("other", 60),
];
const MEALS: [&str; 5] = [
    "breakfast",
    "morning_snack",
    "lunch",
    "afternoon_snack",
    "dinner",
];
const REVIEW: &str = "Il peso scende con un buon ritmo, quindi le calorie non cambiano. Il merluzzo del \
    mercoledì saltava spesso: al suo posto c'è un'altra frittata con patate.";

/// Enters twelve weeks up to today, in order and through the API, so that the example data follows
/// the same rules as real data.
async fn fill(api: &Router, pool: &SqlitePool, today: Date) -> Result<()> {
    let first = monday_of(today)? - (7 * WEEKS).days();
    let goal = json!({ "height_cm": 178, "target_kg": 80 });
    let body = json!({ "sex": "male", "birth_year": 1985, "activity": "light" });
    send(api, "PUT", "/goal", goal).await?;
    send(api, "PUT", "/body", body).await?;

    for (n, day) in (0..).zip(first.series(1.day()).take_while(|day| *day <= today)) {
        let (week, weekday) = (n / 7, n % 7);
        let is_today = day == today;
        let pick = |length: usize| n as usize % length;

        // Today's weight and night are left for the user to enter.
        if weekday % 2 == 0 && weekday < 6 && week != EMPTY_WEEK && !is_today {
            let kg = START_KG - KG_PER_DAY * n as f64 + SCALE_NOISE[pick(SCALE_NOISE.len())];
            let kg = (kg * 10.0).round() / 10.0;
            send(api, "PUT", &format!("/weight/{day}"), json!({ "kg": kg })).await?;
        }
        if weekday == 0 {
            start_plans(api, pool, day, week).await?;
        }
        if week == EMPTY_WEEK {
            continue;
        }
        if weekday == 3 && week % 2 == 0 {
            swap(api, day, "dinner").await?;
        }
        log_meals(api, day, n, is_today).await?;
        if is_today {
            continue;
        }

        let minutes = SLEEP_MINUTES[pick(SLEEP_MINUTES.len())];
        if n % 13 != 7 {
            let quality = (minutes - 270) / 45 + n % 2;
            let night = json!({ "minutes": minutes, "quality": quality.clamp(1, 5) });
            send(api, "PUT", &format!("/sleep/nights/{day}"), night).await?;
        }
        // Mostly after short nights, to show what a pattern looks like.
        if (minutes < 420 && n % 5 != 0) || n % 16 == 1 {
            let (name, kcal) = EXTRAS[n as usize / 3 % EXTRAS.len()];
            let extra = json!({ "name": name, "kcal": kcal });
            send(api, "POST", &format!("/diet/days/{day}/extras"), extra).await?;
        }
        log_training(api, day, n).await?;
    }
    swap(api, today + 1.day(), "lunch").await?;
    start_shopping(api, today).await
}

/// Takes the first alternative.
async fn swap(api: &Router, day: Date, meal: &str) -> Result<()> {
    let path = format!("/diet/days/{day}/meals/{meal}");
    let dishes = send(api, "GET", &format!("{path}/alternatives"), Value::Null).await?;
    let dish = json!({ "name": dishes[0]["name"] });
    send(api, "PUT", &format!("{path}/swap"), dish).await?;
    Ok(())
}

/// Starts a shopping list, with a few things in the trolley.
async fn start_shopping(api: &Router, today: Date) -> Result<()> {
    let list = json!({ "starts_on": today, "days": 7 });
    send(api, "PUT", "/diet/shopping", list).await?;
    for food in ["Frutta di stagione", "Pane integrale", "Patate"] {
        let bought = json!({ "food": food, "bought": true });
        send(api, "PUT", "/diet/shopping/bought", bought).await?;
    }
    Ok(())
}

async fn start_plans(api: &Router, pool: &SqlitePool, day: Date, week: i64) -> Result<()> {
    if week == 0 {
        let start = json!({ "starts_on": day });
        send(api, "POST", "/diet/plan/standard", start).await?;
    }
    if week == REVIEW_WEEK {
        let plan = diet::load_latest_plan(pool).await?;
        let target_kcal = plan.context("there is no plan to review")?.target_kcal;
        let mut meals = standard_diet::week(target_kcal);
        let omelette = meals[1][4].clone();
        meals[2][4] = omelette;
        diet::save_ai_plan(pool, day, target_kcal, &meals, REVIEW).await?;
    }
    if let Some(level) = LEVEL_WEEKS.iter().position(|start| *start == week) {
        let start = json!({ "starts_on": day, "level": level + 1 });
        send(api, "POST", "/training/plan/standard", start).await?;
    }
    Ok(())
}

async fn log_meals(api: &Router, day: Date, n: i64, is_today: bool) -> Result<()> {
    for (index, meal) in (0..).zip(MEALS) {
        // Only breakfast is over today, and some evenings were never entered.
        if (is_today && index > 0) || (index == 4 && n % 10 == 6) {
            continue;
        }
        let is_disliked = index == 4 && n % 7 == 2 && n / 7 < REVIEW_WEEK;
        let skipped = !is_today && (is_disliked || (5 * n + index) % 23 == 0);
        let status = json!({ "status": if skipped { "skipped" } else { "eaten" } });
        send(
            api,
            "PUT",
            &format!("/diet/days/{day}/meals/{meal}"),
            status,
        )
        .await?;
    }
    Ok(())
}

async fn log_training(api: &Router, day: Date, n: i64) -> Result<()> {
    let training = send(api, "GET", &format!("/training/days/{day}"), Value::Null).await?;
    if let Some(planned) = training["planned"]["minutes"].as_i64() {
        // At most twice in two weeks, so that the app suggests the next level.
        let log = if n % 9 == 4 {
            json!({ "status": "skipped" })
        } else {
            json!({ "status": "done", "minutes": planned + 5 * (n % 3 - 1) })
        };
        send(api, "PUT", &format!("/training/days/{day}/planned"), log).await?;
    }
    if n % 12 == 8 {
        let (sport, minutes) = SESSIONS[n as usize / 12 % SESSIONS.len()];
        let session = json!({ "sport": sport, "minutes": minutes });
        send(
            api,
            "POST",
            &format!("/training/days/{day}/sessions"),
            session,
        )
        .await?;
    }
    Ok(())
}

async fn send(api: &Router, method: &str, path: &str, body: Value) -> Result<Value> {
    let request = Request::builder()
        .method(method)
        .uri(format!("/api/v1{path}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))?;
    let response = api.clone().oneshot(request).await?;
    let status = response.status();
    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await?;
    ensure!(
        status.is_success(),
        "{method} {path} failed: {}",
        String::from_utf8_lossy(&body)
    );
    Ok(serde_json::from_slice(&body).unwrap_or_default())
}
