/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 06:05:00.000000
+ Revised: 	2026/12/23 06:05:00.000000
*/

//! What an entry answers (entered, on the waiting list, or no address yet), and which ids a withdrawal tries, read
//! from the player's entered list.

use std::collections::BTreeSet;

use serde_json::Value;

use super::EventSummary;

/// TCG+'s `team_status` of an entry on the waiting list.
pub const WAITING_LIST: &str = "alternate winning";

/// What an entry answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entry {
    /// The player is in.
    Entered,
    /// The event is full: the player is on its waiting list.
    Waitlisted,
    /// TCG+ has no address for the player yet: the entry must be finished on TCG+'s site.
    NeedsAddress,
}

impl Entry {
    /// The outcome in the `success` part of the entry's answer.
    pub(crate) fn of(success: &Value) -> Self {
        if success.get("not_registered_address").and_then(Value::as_bool) == Some(true) {
            Self::NeedsAddress
        } else if success.get("team_status").and_then(Value::as_str) == Some(WAITING_LIST) {
            Self::Waitlisted
        } else {
            Self::Entered
        }
    }
}

/// The ids a withdrawal of `event` tries, in order: the entry's own `id` in the entered list when it differs from the
/// event's, then the event's id. An id that belongs to another entry is left out (another entry's own id, or another
/// entered event's id), so a withdrawal never hits another entry. Empty entries leave the event's id alone.
#[must_use]
pub fn withdraw_targets(event: i64, entries: &[EventSummary]) -> Vec<i64> {
    let events: BTreeSet<i64> = entries.iter().map(entry_event).collect();
    let own: BTreeSet<i64> = entries
        .iter()
        .filter(|entry| entry_event(entry) == event)
        .map(|entry| entry.id)
        .collect();
    let mut targets: Vec<i64> = own.into_iter().filter(|id| *id != 0 && !events.contains(id)).collect();
    let is_another_entry = entries
        .iter()
        .any(|entry| entry_event(entry) != event && entry.id == event);
    if !is_another_entry {
        targets.push(event);
    }
    targets
}

/// The event an entry in the list is for: its `event_id` when it has one, else its own `id`.
fn entry_event(entry: &EventSummary) -> i64 {
    entry.event_id.filter(|id| *id != 0).unwrap_or(entry.id)
}

#[cfg(test)]
mod tests {
    use super::{Entry, WAITING_LIST, withdraw_targets};
    use crate::answers::EventSummary;
    use serde_json::json;

    fn entry(id: i64, event_id: Option<i64>) -> EventSummary {
        EventSummary {
            id,
            start_datetime: None,
            timezone: None,
            event_series_title: None,
            organizer_name: None,
            team_count: None,
            team_status_id: None,
            event_id,
        }
    }

    #[test]
    fn an_entry_answers_entered_waiting_or_no_address() {
        assert_eq!(Entry::of(&json!({"team_status": "applied"})), Entry::Entered);
        assert_eq!(Entry::of(&json!({})), Entry::Entered);
        assert_eq!(Entry::of(&json!({"team_status": WAITING_LIST})), Entry::Waitlisted);
        assert_eq!(Entry::of(&json!({"not_registered_address": true})), Entry::NeedsAddress);
    }

    #[test]
    fn a_withdrawal_tries_the_entry_then_the_event() {
        // the entry's own id 900 for event 42; another event (7) is entered as 800
        let entered = [entry(900, Some(42)), entry(800, Some(7))];
        assert_eq!(withdraw_targets(42, &entered), [900, 42]);
    }

    #[test]
    fn a_withdrawal_with_the_event_id_alone_tries_only_it() {
        assert_eq!(withdraw_targets(42, &[entry(42, None)]), [42]);
        assert_eq!(withdraw_targets(42, &[]), [42]);
    }

    #[test]
    fn a_withdrawal_never_uses_another_entrys_id() {
        // event 42's id is the entry id of another entry (for event 7): it must not be used
        let entered = [entry(900, Some(42)), entry(42, Some(7))];
        assert_eq!(withdraw_targets(42, &entered), [900]);
        // an entry id that is another entered event's id is left out
        let clash = [entry(7, Some(42)), entry(33, Some(7))];
        assert_eq!(withdraw_targets(42, &clash), [42]);
    }
}
