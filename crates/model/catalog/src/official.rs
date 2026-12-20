/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/20 16:08:49.798792
+ Revised: 	2026/12/20 17:15:22.365825
*/

//! Leaders already released that optcgapi.com doesn't list yet (it can lag a release by days): timtapper's own list,
//! `crates/tools/leaders/data/official_leaders.json`, written by hand from Bandai's English card list. The app reads it
//! from the project's main branch, so a leader added there reaches every install without an app update; the builder
//! bundles it. The card API's own record wins as soon as it has the card.

/// The list on the project's main branch.
pub const LIST_URL: &str =
    "https://raw.githubusercontent.com/Ran-n/timtapper/main/crates/tools/leaders/data/official_leaders.json";
/// A listed leader's finished portrait there, with `{code}` for the card code.
pub const PORTRAIT_URL: &str =
    "https://raw.githubusercontent.com/Ran-n/timtapper/main/crates/app/timtapper/assets/leaders/{code}.webp";

use std::collections::BTreeSet;

use crate::{LeaderRecord, set_code_of};

/// Reads `official_leaders.json`.
///
/// # Errors
/// JSON not in this format, a code that isn't a card code of its set, or a leader without a name or colours.
pub fn parse(json: &str) -> Result<Vec<LeaderRecord>, String> {
    let leaders: Vec<LeaderRecord> = serde_json::from_str(json).map_err(|e| format!("official leaders: {e}"))?;
    let wrong = |l: &&LeaderRecord| {
        set_code_of(&l.code) != Some(l.set_code.as_str()) || l.name.trim().is_empty() || l.colors.is_empty()
    };
    match leaders.iter().find(wrong) {
        Some(l) => Err(format!(
            "official leaders: {:?} is incomplete or not of its set",
            l.code
        )),
        None => Ok(leaders),
    }
}

/// `listed` with the `official` leaders it lacks, sorted by code, and the codes that were added.
#[must_use]
pub fn merge(mut listed: Vec<LeaderRecord>, official: Vec<LeaderRecord>) -> (Vec<LeaderRecord>, BTreeSet<String>) {
    let known: BTreeSet<String> = listed.iter().map(|l| l.code.clone()).collect();
    let (online, missing): (Vec<_>, Vec<_>) = official.into_iter().partition(|l| known.contains(&l.code));
    for leader in online {
        tracing::info!(code = %leader.code, "the card API has it now: it can leave official_leaders.json");
    }
    let added = missing.iter().map(|l| l.code.clone()).collect();
    listed.extend(missing);
    listed.sort_by(|a, b| a.code.cmp(&b.code));
    (listed, added)
}
