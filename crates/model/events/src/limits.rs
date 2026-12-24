/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:39:04.516085
+ Revised: 	2026/12/25 00:04:27.339030
*/

//! What the database takes: the longest event name, the most rounds, the largest count, the date format.

/// The longest opponent's name, in characters.
pub const OPPONENT_NAME_MAX: usize = 120;

/// The longest event name, in characters.
pub const EVENT_NAME_MAX: usize = 120;
/// The longest store of an event, in characters (the `event.store` column's check).
pub const STORE_MAX: usize = 120;

/// The most rounds an event can hold. A backup holds the same limit, so every event that can be written can be restored.
pub const ROUNDS_MAX: usize = 64;

/// The most a placement or player count can be.
pub const COUNT_MAX: u32 = 100_000;

/// A placement or player count: a whole number from 1 to [`COUNT_MAX`].
#[must_use]
pub fn is_count(value: u32) -> bool {
    (1..=COUNT_MAX).contains(&value)
}

/// An ISO date, `YYYY-MM-DD`: a four-digit year, and a month and day that exist.
#[must_use]
pub fn is_iso_date(s: &str) -> bool {
    let parts: Vec<&str> = s.split('-').collect();
    let [y, m, d] = parts.as_slice() else { return false };
    let number = |p: &str, len: usize| {
        (p.len() == len && p.bytes().all(|b| b.is_ascii_digit()))
            .then(|| p.parse::<u32>().ok())
            .flatten()
    };
    let (Some(year), Some(month), Some(day)) = (number(y, 4), number(m, 2), number(d, 2)) else {
        return false;
    };
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    year >= 1 && (1..=days).contains(&day)
}
