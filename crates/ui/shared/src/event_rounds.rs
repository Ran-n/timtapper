/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 00:31:54.377131
+ Revised: 	2026/12/26 02:25:13.391146
*/

//! The Swiss rounds stepped to on an event, remembered per event with the players it had then: with another count the
//! rules' number is right again. The setting reads `"<event id>:<players>:<rounds>;…"`, the latest set first.

use timtapper_prefs::EVENT_SWISS_ROUNDS;

use crate::{SettingsStore, remember_setting};

/// How many events' rounds are kept: the most recently set, so the setting never grows.
const KEPT_EVENTS: usize = 30;

/// The rounds set on one event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SteppedRounds {
    /// The event's id.
    pub event: i64,
    /// The players it had then.
    pub players: u32,
    /// The Swiss rounds.
    pub rounds: usize,
}

/// Every entry that reads; anything else in the setting is skipped.
fn entries(kept: &str) -> impl Iterator<Item = SteppedRounds> + '_ {
    kept.split(';').filter_map(|entry| {
        let mut parts = entry.split(':');
        let read = SteppedRounds {
            event: parts.next()?.parse().ok()?,
            players: parts.next()?.parse().ok()?,
            rounds: parts.next()?.parse().ok()?,
        };
        parts.next().is_none().then_some(read)
    })
}

fn write(settings: &dyn SettingsStore, all: impl Iterator<Item = SteppedRounds>) {
    let kept: Vec<String> = all
        .take(KEPT_EVENTS)
        .map(|e| format!("{}:{}:{}", e.event, e.players, e.rounds))
        .collect();
    remember_setting(settings, EVENT_SWISS_ROUNDS, &kept.join(";"));
}

/// The rounds set on `event` while it had `players`.
#[must_use]
pub fn stepped_rounds(settings: &dyn SettingsStore, event: i64, players: u32) -> Option<usize> {
    let kept = settings.get(EVENT_SWISS_ROUNDS)?;
    let found = entries(&kept).find(|e| e.event == event && e.players == players);
    found.map(|e| e.rounds)
}

/// Remembers `stepped`, in place of what its event had.
pub fn step_rounds(settings: &dyn SettingsStore, stepped: SteppedRounds) {
    let kept = settings.get(EVENT_SWISS_ROUNDS).unwrap_or_default();
    let others = entries(&kept).filter(|e| e.event != stepped.event);
    write(settings, std::iter::once(stepped).chain(others));
}

/// Forgets the rounds set on an event that is gone: the database gives its id out again.
pub fn forget_rounds(settings: &dyn SettingsStore, event: i64) {
    let kept = settings.get(EVENT_SWISS_ROUNDS).unwrap_or_default();
    if entries(&kept).any(|e| e.event == event) {
        write(settings, entries(&kept).filter(|e| e.event != event));
    }
}

/// Gives the rounds set on event `from`, merged into `to`, to `to`, unless it has its own.
pub fn move_rounds(settings: &dyn SettingsStore, from: i64, to: i64) {
    let kept = settings.get(EVENT_SWISS_ROUNDS).unwrap_or_default();
    let moved = entries(&kept).find(|e| e.event == from);
    let taken = entries(&kept).any(|e| e.event == to);
    forget_rounds(settings, from);
    if let Some(moved) = moved.filter(|_| !taken && from != to) {
        step_rounds(settings, SteppedRounds { event: to, ..moved });
    }
}

/// Forgets every event's rounds: a restored backup numbers its events anew.
pub fn forget_all_rounds(settings: &dyn SettingsStore) {
    if settings.get(EVENT_SWISS_ROUNDS).is_some_and(|kept| !kept.is_empty()) {
        remember_setting(settings, EVENT_SWISS_ROUNDS, "");
    }
}
