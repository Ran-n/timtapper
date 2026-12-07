/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:07.011790
+ Revised: 	2026/12/05 21:44:35.144678
*/

//! English release dates of every set, from Limitless TCG's set list (optcgapi.com has none), as
//! `catalog/limitless.py` reads them. The page is HTML: one table row per set whose first three cells are its code,
//! name and release date (`OP16 | The Time of Battle | 12 Jun 26`); every other row is skipped.

use std::collections::BTreeMap;

use crate::day::day_from_parts;

/// The set list's address.
pub const SETS_URL: &str = "https://onepiece.limitlesstcg.com/cards";

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// The day a cell like `"12 Jun 26"` names (`"2026-06-12"`); `None` for anything else. Months are matched in
/// English whatever the device's language.
#[must_use]
pub fn parse_date(cell: &str) -> Option<String> {
    let mut parts = cell.split(' ');
    let (day, month, year) = (parts.next()?, parts.next()?, parts.next()?);
    let digits = |s: &str, lens: &[usize]| lens.contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit());
    if parts.next().is_some() || !digits(day, &[1, 2]) || !digits(year, &[2]) {
        return None;
    }
    let month = MONTHS.iter().position(|m| *m == month)?;
    let month = u32::try_from(month).ok()? + 1;
    day_from_parts(2000 + year.parse::<u32>().ok()?, month, day.parse().ok()?)
}

/// Set code to release day, for every row that has both. A row with a set code but an unreadable date is logged.
#[must_use]
pub fn parse_release_dates(html: &str) -> BTreeMap<String, String> {
    let mut releases = BTreeMap::new();
    for cells in crate::html::table_rows(html) {
        let [code, _, date, ..] = cells.as_slice() else {
            continue;
        };
        let digits = code.trim_start_matches(|c: char| c.is_ascii_uppercase());
        let shaped = digits.len() < code.len() && !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit());
        if !shaped {
            continue;
        }
        if let Some(day) = parse_date(date) {
            releases.insert(code.clone(), day);
        } else {
            tracing::warn!(set = %code, date = %date, "skipping set with unreadable release date");
        }
    }
    releases
}
