/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 11:20:56.808369
+ Revised: 	2026/12/15 15:01:53.584357
*/

//! The rounds kept open per event, remembered between runs (the Python app's (1.5.0) `ui/event_view.py`'s open rounds):
//! the string the setting keeps, read and written as plain functions so the page only says which event and rounds.

use std::cmp::Ordering;
use std::collections::BTreeSet;

/// How many events' open rounds are kept: the most recently shown, so the setting never grows.
pub(crate) const KEPT_EVENTS: usize = 30;

/// Each event in `kept` (`"<event id>:<round>,<round>…;<event id>:…"`, the latest shown first) with its line.
fn kept_events(kept: Option<&str>) -> impl Iterator<Item = (i64, &str)> {
    kept.unwrap_or_default()
        .split(';')
        .filter_map(|entry| entry.split_once(':'))
        .filter_map(|(event, rounds)| Some((event.trim().parse().ok()?, rounds)))
}

/// The rounds kept open for event `id` in `kept`; none when it has none kept.
pub(crate) fn kept_open_rounds(kept: Option<&str>, id: i64) -> BTreeSet<u32> {
    kept_events(kept)
        .find(|(event, _)| *event == id)
        .map(|(_, rounds)| rounds.split(',').filter_map(|r| r.trim().parse().ok()).collect())
        .unwrap_or_default()
}

/// `open` once round `deleted` is gone: its own entry drops, and each later round (the store renumbers those down by
/// one) keeps its open state under its new number.
pub(crate) fn open_after_delete(open: &BTreeSet<u32>, deleted: u32) -> BTreeSet<u32> {
    open.iter()
        .filter_map(|&round| match round.cmp(&deleted) {
            Ordering::Less => Some(round),
            Ordering::Equal => None,
            Ordering::Greater => Some(round - 1),
        })
        .collect()
}

/// `kept` with event `id`'s `open` rounds first (none open: left out), the other events after it, up to
/// [`KEPT_EVENTS`].
pub(crate) fn open_rounds_key(kept: Option<&str>, id: i64, open: &BTreeSet<u32>) -> String {
    let rounds: Vec<String> = open.iter().map(u32::to_string).collect();
    let this = (!open.is_empty()).then(|| format!("{id}:{}", rounds.join(",")));
    let others = kept_events(kept)
        .filter(|(event, _)| *event != id)
        .map(|(event, rounds)| format!("{event}:{rounds}"));
    this.into_iter()
        .chain(others)
        .take(KEPT_EVENTS)
        .collect::<Vec<_>>()
        .join(";")
}
