/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:06.009772
+ Revised: 	2026/12/20 02:24:02.658942
*/

//! Calendar days as ISO `YYYY-MM-DD` text: release dates compare as text, so no date library is needed.

/// `text` is a real calendar day written `YYYY-MM-DD` (`"2026-02-29"` is not: 2026 is no leap year).
#[must_use]
pub fn is_iso_day(text: &str) -> bool {
    let bytes = text.as_bytes();
    let shaped = bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(i, b)| i == 4 || i == 7 || b.is_ascii_digit());
    shaped && day_from_parts(number(&text[..4]), number(&text[5..7]), number(&text[8..])).is_some()
}

/// The ISO text of the day `year`-`month`-`day`, `None` when there is no such day (31 February).
#[must_use]
pub fn day_from_parts(year: u32, month: u32, day: u32) -> Option<String> {
    // year 1 onwards, as timtapper_events' dates (there is no year 0)
    let valid = year >= 1 && (1..=12).contains(&month) && day >= 1 && day <= days_in(year, month);
    valid.then(|| format!("{year:04}-{month:02}-{day:02}"))
}

fn number(digits: &str) -> u32 {
    digits.parse().unwrap_or(0)
}

fn days_in(year: u32, month: u32) -> u32 {
    match month {
        2 if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// The UTC moment `secs` seconds after the Unix epoch, as `YYYY-MM-DDTHH:MM:SSZ`. The text is fixed width, so it
/// compares in time order, and a day alone (`YYYY-MM-DD`, as older builds wrote it) sorts before every moment of its day.
#[must_use]
pub fn stamp_from_unix(secs: i64) -> String {
    let of_day = secs.rem_euclid(86_400);
    format!(
        "{}T{:02}:{:02}:{:02}Z",
        day_from_unix(secs),
        of_day / 3600,
        of_day % 3600 / 60,
        of_day % 60
    )
}

/// The UTC day `secs` seconds after the Unix epoch, as ISO text (Howard Hinnant's `civil_from_days`).
#[must_use]
pub fn day_from_unix(secs: i64) -> String {
    let days = secs.div_euclid(86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}
