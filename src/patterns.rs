//! Whether two things the user logs go together, such as short nights and extras.
//!
//! A few fixed questions are asked, and each compares two groups of days. A difference only counts when
//! chance would hardly ever produce it. Even then it does not say that one thing causes the other.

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
    sleep,
    training::{self, TrainingDay, WorkoutStatus},
};

/// Older days say little about how the user lives now.
const DAYS: i64 = 12 * 7;
/// Each group needs this many days before the two are compared.
const MIN_DAYS: usize = 8;
/// How often chance alone may produce a difference this large. Low, because five questions are five
/// opportunities to be wrong.
const MAX_CHANCE: f64 = 0.01;
const SHUFFLES: u32 = 5000;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(get_patterns))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
enum Question {
    /// Extras in kcal, on days after a night below the minimum and after other nights.
    ShortNightExtras,
    /// Share of planned workouts done, on days after a night below the minimum and after other nights.
    ShortNightWorkouts,
    /// Minutes of sleep, after days with and without a workout.
    ActiveDaySleep,
    /// How good the sleep felt from 1 to 5, after days with and without extras.
    ExtrasDayQuality,
    /// Extras in kcal, on Saturdays and Sundays and on other days.
    WeekendExtras,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
enum Answer {
    /// One of the groups has too few days.
    TooFewDays,
    /// Chance could explain the difference, so the averages mean nothing.
    Unclear,
    /// Chance would hardly ever produce this difference.
    Different,
}

#[derive(Debug, Serialize, ToSchema)]
struct Group {
    days: usize,
    /// Missing without days.
    average: Option<f64>,
}

impl Group {
    fn new(values: &[f64]) -> Self {
        Self {
            days: values.len(),
            average: (!values.is_empty()).then(|| mean(values)),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
struct Pattern {
    question: Question,
    answer: Answer,
    /// The days that the question is about, such as those after a short night.
    with: Group,
    /// The days they are compared with.
    without: Group,
}

#[derive(Serialize, ToSchema)]
struct Patterns {
    patterns: Vec<Pattern>,
    /// How many days each group needs.
    min_days: usize,
    /// Shorter nights than this are short.
    min_sleep_minutes: i64,
}

/// Compare the days of the last twelve weeks. Today is left out, because it is not over yet.
#[utoipa::path(
    get,
    path = "/patterns/{today}",
    params(("today" = String, Path, format = Date, description = "Today, in the user's time zone")),
    responses((status = 200, body = Patterns))
)]
async fn get_patterns(
    State(state): State<AppState>,
    Path(today): Path<Date>,
) -> Result<Json<Patterns>, ApiError> {
    let min_sleep_minutes = sleep::load_minimum(&state.pool).await?;
    let days = load_days(&state.pool, today, min_sleep_minutes).await?;
    Ok(Json(Patterns {
        patterns: compare_all(&days),
        min_days: MIN_DAYS,
        min_sleep_minutes,
    }))
}

/// What is known about a day. Everything that was not logged is missing, never zero.
#[derive(Clone, Default)]
struct LoggedDay {
    is_weekend: bool,
    /// Whether the night before was short.
    short_night: Option<bool>,
    extras_kcal: Option<f64>,
    workout_done: Option<bool>,
    was_active: Option<bool>,
    next_night: Option<sleep::Rest>,
}

async fn load_days(
    pool: &SqlitePool,
    today: Date,
    min_sleep_minutes: i64,
) -> anyhow::Result<Vec<LoggedDay>> {
    let first = today.checked_sub(DAYS.days())?;
    let nights = sleep::load_nights(pool, first, today).await?;
    let night_of = |day: Date| nights.iter().find(|n| n.day == day).map(|n| n.rest);

    let mut days = Vec::new();
    for day in first.series(1.day()).take_while(|day| *day < today) {
        let meals = diet::load_day(pool, day).await?;
        let (eaten, skipped) = meals.count_logged();
        // Without extras, only a day with every meal logged says that there were none. The others are
        // left out even with extras, or they would raise the average.
        let is_complete = !meals.meals.is_empty() && eaten + skipped == meals.meals.len();
        let workouts = training::load_day(pool, day).await?;
        days.push(LoggedDay {
            is_weekend: day.weekday().to_monday_zero_offset() >= 5,
            short_night: night_of(day).map(|rest| rest.minutes < min_sleep_minutes),
            extras_kcal: is_complete
                .then(|| meals.extras.iter().map(|e| e.kcal).sum::<i64>() as f64),
            workout_done: workouts
                .planned
                .as_ref()
                .and_then(|p| p.status)
                .map(|status| status == WorkoutStatus::Done),
            was_active: was_active(&workouts),
            next_night: night_of(day.tomorrow()?),
        });
    }
    Ok(days)
}

/// Missing when a planned workout was not logged, or without a plan, because nothing is known then.
fn was_active(day: &TrainingDay) -> Option<bool> {
    let status = day.planned.as_ref().map(|p| p.status);
    if !day.sessions.is_empty() || status == Some(Some(WorkoutStatus::Done)) {
        return Some(true);
    }
    (day.has_plan && status != Some(None)).then_some(false)
}

fn compare_all(days: &[LoggedDay]) -> Vec<Pattern> {
    let number = |done: bool| f64::from(u8::from(done));
    vec![
        compare(Question::ShortNightExtras, days, |d| {
            Some((d.short_night?, d.extras_kcal?))
        }),
        compare(Question::ShortNightWorkouts, days, |d| {
            Some((d.short_night?, number(d.workout_done?)))
        }),
        compare(Question::ActiveDaySleep, days, |d| {
            Some((d.was_active?, d.next_night?.minutes as f64))
        }),
        compare(Question::ExtrasDayQuality, days, |d| {
            Some((d.extras_kcal? > 0.0, d.next_night?.quality as f64))
        }),
        compare(Question::WeekendExtras, days, |d| {
            Some((d.is_weekend, d.extras_kcal?))
        }),
    ]
}

/// `sort` tells which group a day belongs to and its value, or nothing when either is unknown.
fn compare(
    question: Question,
    days: &[LoggedDay],
    sort: impl Fn(&LoggedDay) -> Option<(bool, f64)>,
) -> Pattern {
    let (with, without): (Vec<_>, Vec<_>) = days
        .iter()
        .filter_map(sort)
        .partition(|(is_with, _)| *is_with);
    let values = |group: Vec<(bool, f64)>| group.into_iter().map(|(_, v)| v).collect::<Vec<_>>();
    let (with, without) = (values(with), values(without));
    let answer = if with.len() < MIN_DAYS || without.len() < MIN_DAYS {
        Answer::TooFewDays
    } else if chance(&with, &without) <= MAX_CHANCE {
        Answer::Different
    } else {
        Answer::Unclear
    };
    Pattern {
        question,
        answer,
        with: Group::new(&with),
        without: Group::new(&without),
    }
}

fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

/// How often two groups differ at least this much when the days are dealt out at random.
///
/// This permutation test also suits extras, which are zero on most days and large on a few.
fn chance(with: &[f64], without: &[f64]) -> f64 {
    let difference = |all: &[f64]| {
        let (a, b) = all.split_at(with.len());
        (mean(a) - mean(b)).abs()
    };
    let mut all = [with, without].concat();
    // Rounding must not make an equal difference look smaller.
    let actual = difference(&all) - 1e-9;
    // Always the same numbers, so that the answer only changes when the data does.
    let mut random = Random(0x5061_7070_6f6c);
    let mut as_large = 1;
    for _ in 0..SHUFFLES {
        for i in 0..with.len() {
            let j = i + random.below(all.len() - i);
            all.swap(i, j);
        }
        as_large += u32::from(difference(&all) >= actual);
    }
    f64::from(as_large) / f64::from(SHUFFLES + 1)
}

/// The SplitMix64 generator.
struct Random(u64);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) % limit as u64) as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Days after short nights with these extras, then days after other nights.
    fn extras(short: &[f64], other: &[f64]) -> Pattern {
        let day = |short_night, kcal: &f64| LoggedDay {
            short_night: Some(short_night),
            extras_kcal: Some(*kcal),
            ..LoggedDay::default()
        };
        let days: Vec<_> = short
            .iter()
            .map(|kcal| day(true, kcal))
            .chain(other.iter().map(|kcal| day(false, kcal)))
            .collect();
        compare_all(&days).swap_remove(0)
    }

    #[test]
    fn a_large_and_steady_difference_counts() {
        let pattern = extras(&[300.0, 250.0].repeat(5), &[0.0, 0.0, 0.0, 200.0].repeat(5));
        assert_eq!(pattern.question, Question::ShortNightExtras);
        assert_eq!(pattern.answer, Answer::Different);
        assert_eq!(pattern.with.average, Some(275.0));
        assert_eq!(pattern.without.average, Some(50.0));
    }

    #[test]
    fn one_big_evening_is_not_a_pattern() {
        let mut short = [0.0; 10];
        short[3] = 2000.0;
        assert_eq!(extras(&short, &[0.0; 20]).answer, Answer::Unclear);
        assert_eq!(extras(&[0.0; 10], &[0.0; 20]).answer, Answer::Unclear);
    }

    #[test]
    fn few_days_are_never_compared() {
        let pattern = extras(&[900.0; MIN_DAYS - 1], &[0.0; 40]);
        assert_eq!(pattern.answer, Answer::TooFewDays);
        assert_eq!(extras(&[], &[]).with.average, None);
    }

    #[test]
    fn random_days_rarely_look_like_a_pattern() {
        let mut random = Random(1);
        let mut value = || random.below(500) as f64;
        let wrong = (0..200)
            .filter(|_| {
                let short: Vec<_> = (0..15).map(|_| value()).collect();
                let other: Vec<_> = (0..40).map(|_| value()).collect();
                extras(&short, &other).answer == Answer::Different
            })
            .count();
        assert!(wrong <= 6, "{wrong} of 200");
    }
}
