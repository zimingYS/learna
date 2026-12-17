use std::str::FromStr;

use chrono::{DateTime, Datelike, Duration, NaiveDate, NaiveTime, Utc};
use chrono_tz::Tz;
use thiserror::Error;

/// Local wall-clock hour at which a new learning day starts.
pub const LEARNING_DAY_START_HOUR: u32 = 4;

/// Returned when an account carries a timezone that is not a valid IANA name.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("invalid IANA timezone: {0}")]
pub struct InvalidTimezone(pub String);

/// Parse an IANA timezone name. Input is trimmed by the caller.
pub fn parse_timezone(value: &str) -> Result<Tz, InvalidTimezone> {
    Tz::from_str(value.trim()).map_err(|_| InvalidTimezone(value.to_owned()))
}

/// The learning date for an instant, using the account timezone and the 04:00 boundary.
pub fn learning_date(timezone: Tz, now: DateTime<Utc>) -> NaiveDate {
    let local = now.with_timezone(&timezone);
    let date = local.date_naive();
    let day_start = NaiveTime::from_hms_opt(LEARNING_DAY_START_HOUR, 0, 0)
        .expect("the learning-day boundary is always a valid clock time");

    if local.time() < day_start {
        date.pred_opt().unwrap_or(date)
    } else {
        date
    }
}

/// The learning date for an instant, using the account timezone and the 04:00 boundary.
pub fn learning_date_in_timezone(
    timezone: &str,
    now: DateTime<Utc>,
) -> Result<NaiveDate, InvalidTimezone> {
    let timezone = parse_timezone(timezone)?;
    Ok(learning_date(timezone, now))
}

/// Format the current learning date as `YYYY-MM-DD`.
pub fn current_learning_date(
    timezone: &str,
    now: DateTime<Utc>,
) -> Result<String, InvalidTimezone> {
    Ok(learning_date_in_timezone(timezone, now)?.to_string())
}

/// The Monday that starts the calendar week containing `date`.
pub fn week_start_monday(date: NaiveDate) -> NaiveDate {
    date - Duration::days(i64::from(date.weekday().num_days_from_monday()))
}

#[cfg(test)]
mod tests {
    use chrono::{NaiveDate, TimeZone};
    use chrono_tz::Asia::Shanghai;

    use super::*;

    fn utc(year: i32, month: u32, day: u32, hour: u32, minute: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(year, month, day, hour, minute, 0)
            .single()
            .expect("valid UTC timestamp")
    }

    #[test]
    fn learning_date_changes_at_0400_local_time() {
        // 2026-12-16 19:59 UTC is 2026-12-17 03:59 in Asia/Shanghai.
        assert_eq!(
            learning_date(Shanghai, utc(2026, 12, 16, 19, 59)),
            NaiveDate::from_ymd_opt(2026, 12, 16).unwrap()
        );
        // 2026-12-16 20:00 UTC is 2026-12-17 04:00 in Asia/Shanghai.
        assert_eq!(
            learning_date(Shanghai, utc(2026, 12, 16, 20, 0)),
            NaiveDate::from_ymd_opt(2026, 12, 17).unwrap()
        );
    }

    #[test]
    fn learning_date_uses_account_timezone() {
        // Same UTC instant is already 2026-12-17 08:00 in Shanghai and 2026-12-17 01:00 in Berlin.
        assert_eq!(
            learning_date(Shanghai, utc(2026, 12, 17, 0, 0)),
            NaiveDate::from_ymd_opt(2026, 12, 17).unwrap()
        );
        assert_eq!(
            learning_date(chrono_tz::Europe::Berlin, utc(2026, 12, 17, 0, 0)),
            NaiveDate::from_ymd_opt(2026, 12, 16).unwrap()
        );
    }

    #[test]
    fn rejects_unknown_timezone() {
        assert!(parse_timezone("Mars/Olympus").is_err());
        assert!(parse_timezone("Asia/Shanghai").is_ok());
    }

    #[test]
    fn week_starts_on_monday() {
        let wednesday = NaiveDate::from_ymd_opt(2026, 12, 16).unwrap();
        let previous_monday = NaiveDate::from_ymd_opt(2026, 12, 14).unwrap();
        assert_eq!(week_start_monday(wednesday), previous_monday);

        let monday = NaiveDate::from_ymd_opt(2026, 12, 14).unwrap();
        assert_eq!(week_start_monday(monday), monday);

        let sunday = NaiveDate::from_ymd_opt(2026, 12, 20).unwrap();
        assert_eq!(week_start_monday(sunday), previous_monday);
    }
}
