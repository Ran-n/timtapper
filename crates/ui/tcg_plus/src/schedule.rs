/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 00:38:18.833980
+ Revised: 	2026/12/23 15:00:26.519242
*/

//! When the live follower checks next (item 52): the entered events every fifteen minutes, each running event every
//! `LIVE_EVERY`. The state decides the next wait: the earliest check due, never sooner than `MIN_WAIT` and never later
//! than `LIVE_EVERY`. Pure, so the timing is tested with a fake clock (unix seconds passed in).

use std::{
    collections::{BTreeMap, BTreeSet},
    time::Duration,
};

use timtapper_events::Event;

use crate::live::LIVE_EVERY;

/// The pause between two reads of the entered events.
pub const ENTERED_EVERY: Duration = Duration::from_mins(15);
/// The shortest wait: a due check is never asked for sooner.
pub const MIN_WAIT: Duration = Duration::from_secs(5);
/// The wait while no sign-in is saved: nothing is called, the sign-in is looked at again.
pub const IDLE: Duration = Duration::from_mins(1);

/// Whole seconds of a duration, as the clock counts them.
fn secs(duration: Duration) -> i64 {
    i64::try_from(duration.as_secs()).unwrap_or(i64::MAX)
}

/// The stored events that are being followed now: TCG+ events starting `today` that TCG+ hasn't finished (by id).
#[must_use]
pub fn running_today(events: &[Event], today: &str) -> Vec<i64> {
    events
        .iter()
        .filter(|event| event.tcg_plus_event_id.is_some() && event.date == today && !event.finished)
        .map(|event| event.id)
        .collect()
}

/// What the follower has checked, and when each check is next due.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Schedule {
    /// When the entered events are read next (unix seconds; 0 at the start, so the first read is at once).
    entered_at: i64,
    /// Per followed event (stored id): when its next check is due.
    due: BTreeMap<i64, i64>,
    /// The events whose next check was already brought forward (`hurry`): once per check.
    hurried: BTreeSet<i64>,
    /// The events whose end was told: no more checks.
    ended: BTreeSet<i64>,
    /// The TCG+ ids the person was asked about this session: not asked again until the app is restarted.
    asked: BTreeSet<i64>,
}

impl Schedule {
    /// Whether the entered events are due to be read at `now`.
    #[must_use]
    pub fn entered_due(&self, now: i64) -> bool {
        now >= self.entered_at
    }

    /// Records that the entered events were read at `now`.
    pub fn entered_checked(&mut self, now: i64) {
        self.entered_at = now + secs(ENTERED_EVERY);
    }

    /// Whether event `event` (stored id) is due a check at `now`: not ended, and its time has come.
    #[must_use]
    pub fn live_due(&self, event: i64, now: i64) -> bool {
        !self.ended.contains(&event) && self.due.get(&event).is_none_or(|at| now >= *at)
    }

    /// Records a check of event `event` at `now`: the next one is due in `LIVE_EVERY`.
    pub fn live_checked(&mut self, event: i64, now: i64) {
        self.due.insert(event, now + secs(LIVE_EVERY));
        self.hurried.remove(&event);
    }

    /// Brings every followed event's next check forward to `MIN_WAIT` after its last one: the person opened an event
    /// screen and wants what is new now. The floor holds however often screens are opened.
    pub fn hurry(&mut self) {
        let sooner = secs(LIVE_EVERY) - secs(MIN_WAIT);
        for (event, at) in &mut self.due {
            if !self.hurried.contains(event) {
                *at -= sooner;
            }
        }
        self.hurried.extend(self.due.keys());
    }

    /// Records that event `event`'s end was told: it is not checked again.
    pub fn live_ended(&mut self, event: i64) {
        self.ended.insert(event);
        self.due.remove(&event);
    }

    /// Whether the person has been asked about this TCG+ event this session.
    #[must_use]
    pub fn was_asked(&self, tcg_id: i64) -> bool {
        self.asked.contains(&tcg_id)
    }

    /// Records that the person was asked about this TCG+ event.
    pub fn asked(&mut self, tcg_id: i64) {
        self.asked.insert(tcg_id);
    }

    /// How long to wait from `now`: until the earliest check due among the `running` events and the entered read,
    /// within `MIN_WAIT` and `LIVE_EVERY`.
    #[must_use]
    pub fn next_wait(&self, now: i64, running: &[i64]) -> Duration {
        let next = running
            .iter()
            .filter(|event| !self.ended.contains(event))
            .map(|event| self.due.get(event).copied().unwrap_or(now))
            .fold(self.entered_at, i64::min);
        Duration::from_secs(u64::try_from(next - now).unwrap_or(0)).clamp(MIN_WAIT, LIVE_EVERY)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::{ENTERED_EVERY, IDLE, MIN_WAIT, Schedule, running_today, secs};
    use crate::live::LIVE_EVERY;

    const NOW: i64 = 1_000_000;

    #[test]
    fn the_entered_events_are_read_at_once_then_every_fifteen_minutes() {
        let mut schedule = Schedule::default();
        assert!(schedule.entered_due(NOW));
        schedule.entered_checked(NOW);
        assert!(!schedule.entered_due(NOW + 60));
        assert!(schedule.entered_due(NOW + secs(ENTERED_EVERY)));
    }

    #[test]
    fn a_running_event_is_checked_every_three_minutes_until_it_ends() {
        let mut schedule = Schedule::default();
        assert!(schedule.live_due(7, NOW));
        schedule.live_checked(7, NOW);
        assert!(!schedule.live_due(7, NOW + 60));
        assert!(schedule.live_due(7, NOW + secs(LIVE_EVERY)));
        schedule.live_ended(7);
        assert!(!schedule.live_due(7, NOW + 3600), "an ended event is not checked again");
    }

    #[test]
    fn opening_an_event_brings_its_check_forward_to_the_floor_and_no_sooner() {
        let mut schedule = Schedule::default();
        schedule.entered_checked(NOW);
        schedule.live_checked(7, NOW);
        schedule.hurry();
        schedule.hurry();
        assert!(
            !schedule.live_due(7, NOW + 4),
            "opened twice, still five seconds after the last check"
        );
        assert!(schedule.live_due(7, NOW + secs(MIN_WAIT)));
        assert_eq!(schedule.next_wait(NOW, &[7]), MIN_WAIT);
        schedule.live_checked(7, NOW + 5);
        assert!(!schedule.live_due(7, NOW + 60), "after that check the cadence is back");
        schedule.live_ended(7);
        schedule.hurry();
        assert!(!schedule.live_due(7, NOW + 3600), "an ended event stays ended");
    }

    #[test]
    fn the_next_wait_is_the_earliest_due_check_within_the_floor_and_the_ceiling() {
        let mut schedule = Schedule::default();
        schedule.entered_checked(NOW);
        schedule.live_checked(7, NOW);
        assert_eq!(
            schedule.next_wait(NOW, &[7]),
            LIVE_EVERY,
            "the check of 7 is due in three minutes"
        );
        assert_eq!(
            schedule.next_wait(NOW, &[]),
            LIVE_EVERY,
            "the ceiling holds even when the read is far off"
        );
        assert_eq!(
            schedule.next_wait(NOW + 1000, &[7]),
            MIN_WAIT,
            "a check already due waits the floor"
        );
        assert_eq!(IDLE, Duration::from_mins(1));
    }

    #[test]
    fn an_asked_tcg_id_is_remembered_for_the_session() {
        let mut schedule = Schedule::default();
        assert!(!schedule.was_asked(9));
        schedule.asked(9);
        assert!(schedule.was_asked(9));
    }

    #[test]
    fn only_running_tcg_events_of_today_are_followed() {
        let event = |id: i64, date: &str, tcg: Option<i64>, finished: bool| timtapper_events::Event {
            id,
            name: String::new(),
            event_type: timtapper_events::EventType::from_key("locals").expect("a type"),
            date: date.into(),
            leader: None,
            notes: String::new(),
            store: String::new(),
            rounds: Vec::new(),
            placement: None,
            players: None,
            dropped: false,
            finished,
            set_code: None,
            source: timtapper_events::Source::TcgPlus,
            tcg_plus_event_id: tcg,
            refreshed_at: None,
            user_set: std::collections::BTreeSet::new(),
        };
        let events = [
            event(1, "2026-12-23", Some(11), false),
            event(2, "2026-12-22", Some(12), false),
            event(3, "2026-12-23", None, false),
            event(4, "2026-12-23", Some(14), true),
        ];
        assert_eq!(running_today(&events, "2026-12-23"), vec![1]);
    }
}
