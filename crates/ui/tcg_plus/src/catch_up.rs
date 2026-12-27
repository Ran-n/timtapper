/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 01:46:20.471810
+ Revised: 	2026/12/27 06:08:10.917680
*/

//! The order past events are read again in: the one the person just opened first. An event TCG+ refuses is left for a day, and a refusal that every call would meet (no network, a block, an expired sign-in) puts the rest off.

use std::collections::BTreeMap;

/// How long a refusal that every call would meet puts the reads off (seconds).
const PAUSE: i64 = 15 * 60;
/// How long an event just read isn't read again, whatever its rule says (seconds).
const GAP: i64 = 25 * 60;
/// How long an event TCG+ refused isn't tried again (seconds).
const DAY: i64 = 86_400;

/// What rests, what was opened, and when reading goes on.
#[derive(Debug, Default)]
pub(crate) struct CatchUp {
    /// When each event tried may be tried again (Unix seconds).
    not_before: BTreeMap<i64, i64>,
    opened: Option<i64>,
    paused_until: i64,
}

impl CatchUp {
    /// The person opened past event `event` and its last read is old: it is read next, also when it was just refused.
    pub(crate) fn open(&mut self, event: i64) {
        self.not_before.remove(&event);
        self.opened = Some(event);
        self.paused_until = 0;
    }

    /// Whether reading is put off at `now`.
    pub(crate) const fn paused(&self, now: i64) -> bool {
        now < self.paused_until
    }

    /// The event to read now, which then rests for a while: the opened one, else the first of `stale` that may be.
    pub(crate) fn take(&mut self, stale: &[i64], now: i64) -> Option<i64> {
        let event = self.opened.take().or_else(|| self.waiting(stale, now))?;
        self.not_before.insert(event, now + GAP);
        Some(event)
    }

    /// The first of `stale` that may be tried now.
    pub(crate) fn waiting(&self, stale: &[i64], now: i64) -> Option<i64> {
        let resting = |event: &i64| self.not_before.get(event).is_some_and(|at| now < *at);
        stale.iter().copied().find(|event| !resting(event))
    }

    /// TCG+ refused `event` itself (it was withdrawn, say): it is left for a day.
    pub(crate) fn refused(&mut self, event: i64, now: i64) {
        self.not_before.insert(event, now + DAY);
    }

    /// TCG+ can't be reached now: `event` is tried again with the rest, later.
    pub(crate) fn pause(&mut self, event: i64, now: i64) {
        self.not_before.remove(&event);
        self.paused_until = now + PAUSE;
    }
}
