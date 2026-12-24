//! Days, which the database stores as text such as `2026-01-31`.

use jiff::{Timestamp, ToSpan, civil::Date, tz::TimeZone};

use crate::error::ApiError;

pub fn utc_today() -> Date {
    TimeZone::UTC.to_datetime(Timestamp::now()).date()
}

pub fn monday_of(day: Date) -> Result<Date, jiff::Error> {
    day.checked_sub(i64::from(day.weekday().to_monday_zero_offset()).days())
}

/// Every day from the first up to and including the last.
pub fn period(from: Date, to: Date) -> impl Iterator<Item = Date> {
    from.series(1.day()).take_while(move |day| *day <= to)
}

/// Reads a day from the database.
pub fn parse(day: &str) -> Result<Date, sqlx::Error> {
    day.parse()
        .map_err(|error: jiff::Error| sqlx::Error::Decode(error.into()))
}

pub fn check_not_future(day: Date) -> Result<(), ApiError> {
    // The user's day can be ahead of the server's, but never by more than one.
    if day > utc_today() + 1.day() {
        return Err(ApiError::Invalid("La data è nel futuro.".into()));
    }
    Ok(())
}
