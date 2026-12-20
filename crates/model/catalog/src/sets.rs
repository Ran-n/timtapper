/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:08.824321
+ Revised: 	2026/12/20 17:15:15.938731
*/

//! Set codes in display order, main sets, and the set an event on a given day was played in
//! (`catalog/repository.py`'s `sort_set_codes`, `is_main_set` and `set_on`).

use std::collections::BTreeMap;

use crate::Leader;

/// Main sets first, then extra boosters, starters, promo packs; any other prefix after those.
const PREFIX_ORDER: [&str; 4] = ["OP", "EB", "ST", "PRB"];

/// Where a code sorts: (group, prefix rank, prefix, minus number), or after everything for an unparsable code.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum SortKey {
    Parsed {
        group: u8,
        rank: usize,
        prefix: String,
        newest: i64,
    },
    Unparsed(String),
}

fn sort_key(code: &str) -> SortKey {
    let letters = code.bytes().take_while(u8::is_ascii_uppercase).count();
    let (prefix, digits) = code.split_at(letters);
    let number = (letters > 0 && !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
        .then(|| digits.parse::<i64>().ok())
        .flatten();
    let Some(number) = number else {
        return SortKey::Unparsed(code.to_owned());
    };
    let rank = PREFIX_ORDER
        .iter()
        .position(|p| *p == prefix)
        .unwrap_or(PREFIX_ORDER.len());
    SortKey::Parsed {
        group: u8::from(rank == PREFIX_ORDER.len()),
        rank,
        prefix: prefix.to_owned(),
        newest: -number,
    }
}

/// The distinct `codes`, newest first within OP, EB, ST, PRB, then other prefixes, then unparsable codes.
#[must_use]
pub fn sort_set_codes<'a>(codes: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    let mut unique: Vec<&str> = codes.into_iter().collect();
    unique.sort_unstable();
    unique.dedup();
    let mut keyed: Vec<(SortKey, &str)> = unique.into_iter().map(|c| (sort_key(c), c)).collect();
    keyed.sort();
    keyed.into_iter().map(|(_, c)| c.to_owned()).collect()
}

/// The sets `leaders` come from, in [`sort_set_codes`] order (the stand-in has none).
#[must_use]
pub fn set_codes(leaders: &[Leader]) -> Vec<String> {
    sort_set_codes(
        leaders
            .iter()
            .filter(|l| !l.is_stand_in())
            .filter_map(|l| l.set_code.as_deref()),
    )
}

/// A main booster (`OP01`, `OP16`…): the sets formats are named after.
#[must_use]
pub fn is_main_set(code: &str) -> bool {
    matches!(sort_key(code), SortKey::Parsed { group: 0, rank: 0, .. })
}

/// The set an event on `day` (`YYYY-MM-DD`) is played in: the newest main set out by then; extra boosters,
/// starters and promo packs join the format of the main set before them. With no release date known for any main
/// set, the newest of `codes`; with dates known but nothing out yet, `None`.
#[must_use]
pub fn set_on(day: &str, codes: &[String], releases: &BTreeMap<String, String>) -> Option<String> {
    let ordered = sort_set_codes(codes.iter().map(String::as_str));
    let dated: Vec<(&String, &String)> = ordered
        .iter()
        .filter(|c| is_main_set(c))
        .filter_map(|c| releases.get(c).map(|d| (c, d)))
        .collect();
    if dated.is_empty() {
        return ordered.into_iter().next();
    }
    let mut best: Option<(&String, &String)> = None;
    for (code, released) in dated.into_iter().filter(|(_, d)| d.as_str() <= day) {
        if best.is_none_or(|(_, top)| released > top) {
            best = Some((code, released));
        }
    }
    best.map(|(code, _)| code.clone())
}
