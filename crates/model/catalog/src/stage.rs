/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 01:07:49.167634
+ Revised: 	2026/12/23 02:16:46.772729
*/

//! The stage of a main set: the structure decks released after it (ST37, ST38) make the stage OP18.1, the next OP18.2.
//! Derived from the release dates every time, never stored: a corrected date fixes every event. Only the prefixes in
//! [`STAGE_PREFIXES`] count; extra boosters and premium boosters are left out, as the user asked.

use std::collections::{BTreeMap, BTreeSet};

use crate::{is_main_set, is_set_code};

/// The prefixes of the releases that count as a stage of the set before them (structure decks). Adding `EB` or `PRB`
/// later is a one-line change here.
pub const STAGE_PREFIXES: &[&str] = &["ST"];

/// Whether `code` is a release that counts as a stage: a counted prefix followed by digits.
fn is_stage_code(code: &str) -> bool {
    STAGE_PREFIXES.iter().any(|prefix| {
        code.strip_prefix(prefix)
            .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
    })
}

/// The distinct release days of the stage releases after `set`'s release and before the next main set's release,
/// sorted. `None` when `set` has no release date, or no stage release has a date at all (its stage isn't known).
fn stage_days<'a>(set: &str, releases: &'a BTreeMap<String, String>) -> Option<BTreeSet<&'a str>> {
    if !releases.keys().any(|code| is_stage_code(code)) {
        return None;
    }
    let start = releases.get(set)?.as_str();
    let next = releases
        .iter()
        .filter(|(code, day)| is_main_set(code) && day.as_str() > start)
        .map(|(_, day)| day.as_str())
        .min();
    Some(
        releases
            .iter()
            .filter(|(code, day)| {
                is_stage_code(code) && day.as_str() > start && next.is_none_or(|next| day.as_str() < next)
            })
            .map(|(_, day)| day.as_str())
            .collect(),
    )
}

/// The stage of `set` on `day` (`YYYY-MM-DD`): how many stage release days are out by then, each day counted once
/// (ST37 and ST38 on one day are one stage). 0 is the main set itself. `None` when the stage can't be worked out.
#[must_use]
pub fn stage_on(day: &str, set: &str, releases: &BTreeMap<String, String>) -> Option<u32> {
    let days = stage_days(set, releases)?;
    u32::try_from(days.iter().filter(|released| **released <= day).count()).ok()
}

/// How many stages `set` has in the release dates (the stages a filter can pick); `None` when they can't be worked out.
#[must_use]
pub fn stage_count(set: &str, releases: &BTreeMap<String, String>) -> Option<u32> {
    u32::try_from(stage_days(set, releases)?.len()).ok()
}

/// The label a set shows: `OP18` for the main set (stage 0 or none), `OP18.1` for stage 1.
#[must_use]
pub fn stage_label(set: &str, stage: Option<u32>) -> String {
    match stage {
        Some(n) if n > 0 => format!("{set}.{n}"),
        _ => set.to_owned(),
    }
}

/// The label of `set` on `day`, with its stage when it has one (`OP18.1`), else the plain set code.
#[must_use]
pub fn stage_label_on(day: &str, set: &str, releases: &BTreeMap<String, String>) -> String {
    stage_label(set, stage_on(day, set, releases))
}

/// Reads a label back: `OP18.1` is (`OP18`, stage 1). A plain code, or a label whose part after the dot isn't a stage
/// number, is the whole set with no stage (so an old stored `OP18` still means the whole set).
#[must_use]
pub fn parse_stage_label(label: &str) -> (String, Option<u32>) {
    if let Some((set, number)) = label.rsplit_once('.')
        && is_set_code(set)
        && !number.is_empty()
        && number.bytes().all(|b| b.is_ascii_digit())
        && let Ok(stage) = number.parse::<u32>()
        && stage > 0
    {
        return (set.to_owned(), Some(stage));
    }
    (label.to_owned(), None)
}
