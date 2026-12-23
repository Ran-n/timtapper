/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:41.771305
+ Revised: 	2026/12/23 03:08:14.805301
*/

//! The clock, the same on every target (on the web, the browser's): the time now for stamps (a backup's
//! `exported`, the leader check) and today's date where the person is (a new event's default day). Formatting dates
//! for people is the model's and the screens' business.

use jiff::{Timestamp, ZonedDateTime, tz::TimeZone};

/// Seconds since the Unix epoch.
#[must_use]
pub fn now_unix() -> i64 {
    Timestamp::now().as_second()
}

/// Now in UTC as ISO 8601 to the second, e.g. `2026-12-02T10:15:00+00:00` (as the Python app stamps backups).
#[must_use]
pub fn now_iso_utc() -> String {
    Timestamp::now().strftime("%Y-%m-%dT%H:%M:%S+00:00").to_string()
}

/// Today in the local time zone as `YYYY-MM-DD`.
#[must_use]
pub fn today_local() -> String {
    ZonedDateTime::now().strftime("%Y-%m-%d").to_string()
}

/// The day `days` after `day` (`YYYY-MM-DD`, before or after), as `YYYY-MM-DD`; `None` when `day` isn't a date.
#[must_use]
pub fn day_after(day: &str, days: i64) -> Option<String> {
    let date: jiff::civil::Date = day.parse().ok()?;
    let moved = date.checked_add(jiff::Span::new().days(days)).ok()?;
    Some(moved.to_string())
}

/// Seconds from now until the next local midnight; `None` when the time zone can't say where midnight falls.
#[must_use]
pub fn secs_until_midnight() -> Option<u64> {
    let now = ZonedDateTime::now();
    let start = now.date().tomorrow().ok()?.at(0, 0, 0, 0);
    let midnight = TimeZone::system()
        .to_ambiguous_zoned_datetime(start)
        .compatible()
        .ok()?;
    let secs = midnight.timestamp().as_second() - now.timestamp().as_second();
    u64::try_from(secs).ok()
}

/// Now in the local time zone to the second, e.g. `2026-12-02 10:15:00`, as a log line starts.
#[must_use]
pub fn now_local_stamp() -> String {
    ZonedDateTime::now().strftime("%Y-%m-%d %H:%M:%S").to_string()
}

/// The local time of `unix` seconds as `HH:MM`, as the updater's "checked 14:02" says it.
#[must_use]
pub fn local_time_hm(unix: i64) -> String {
    Timestamp::from_second(unix)
        .map(|t| t.to_zoned_datetime(TimeZone::system()).strftime("%H:%M").to_string())
        .unwrap_or_default()
}

/// The Unix seconds of a UTC stamp `YYYY-MM-DD HH:MM:SS` (as `refreshed_at` keeps it); `None` for any other text.
#[must_use]
pub fn unix_of_utc_stamp(stamp: &str) -> Option<i64> {
    let civil = jiff::civil::DateTime::strptime("%Y-%m-%d %H:%M:%S", stamp).ok()?;
    jiff::tz::Offset::UTC
        .to_timestamp(civil)
        .ok()
        .map(jiff::Timestamp::as_second)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn midnight_is_within_a_day_and_a_day_long_at_most_with_a_daylight_change() {
        let secs = secs_until_midnight().expect("the system's time zone knows midnight");
        assert!((1..=25 * 3600).contains(&secs), "{secs}");
    }

    #[test]
    fn stamps_have_the_python_shape() {
        let stamp = now_iso_utc();
        assert_eq!(stamp.len(), "2026-12-02T10:15:00+00:00".len(), "{stamp}");
        assert!(stamp.ends_with("+00:00"), "{stamp}");
        assert_eq!(today_local().len(), 10);
        let logged = now_local_stamp();
        assert_eq!(logged.len(), "2026-12-02 10:15:00".len(), "{logged}");
        assert_eq!((logged.as_bytes()[10], logged.as_bytes()[13]), (b' ', b':'), "{logged}");
        assert!(now_unix() > 1_700_000_000);
    }

    #[test]
    fn a_time_of_day_is_hours_and_minutes_and_an_impossible_one_is_empty() {
        let shown = local_time_hm(1_764_670_500);
        assert_eq!(shown.len(), 5, "{shown}");
        assert_eq!(shown.as_bytes()[2], b':', "{shown}");
        assert_eq!(local_time_hm(i64::MAX), "");
    }

    #[test]
    fn a_utc_stamp_is_read_as_its_unix_seconds_and_other_text_is_refused() {
        assert_eq!(unix_of_utc_stamp("1970-01-02 00:00:00"), Some(86_400));
        let (ten, eleven) = (
            unix_of_utc_stamp("2026-12-21 10:00:00"),
            unix_of_utc_stamp("2026-12-21 11:00:00"),
        );
        assert_eq!(eleven.zip(ten).map(|(a, b)| a - b), Some(3_600));
        assert_eq!(unix_of_utc_stamp("21/12/2026 10:00"), None);
    }
}
