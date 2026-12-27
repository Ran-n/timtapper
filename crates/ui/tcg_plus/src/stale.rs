/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 01:46:20.443808
+ Revised: 	2026/12/27 06:08:11.980785
*/

//! Which stored TCG+ events are read again by themselves, besides the running ones (`schedule.rs`): there is no button.
//! TCG+ publishes the final results after the last round and organisers correct them in the days that follow. So an event
//! not read since its day ended is read at once, one that ran past midnight is read on until its result is in (noon at the
//! latest), and each is read daily until one read is a week past its day: then it is settled, and stays as it is. A settled event is read
//! again when the person opens it, at most daily. Pure: the time is passed in.

use timtapper_clock::unix_of_utc_stamp;
use timtapper_events::Event;

/// The shortest time between two automatic reads of an event that isn't running (seconds).
const DAY: i64 = 86_400;
/// How long after its day an event with no result yet may still be running (seconds).
const RUNS_LATE: i64 = 12 * 60 * 60;
/// How long after its day an event can still change on TCG+ (seconds).
const SETTLES_AFTER: i64 = 7 * DAY;

/// Whether TCG+ gave names in an event's stored standings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Names {
    /// Some row has a name, or no standings are stored.
    Known,
    /// Standings are stored and not one row has a name: an import before 2.7.0 left them out.
    Missing,
}

/// Whether past event `event` is due to be read again at `now`, on local day `today`. `since` is when this device first
/// ran a version that reads events by itself: one with no names read before that is read once more, and only once, since
/// TCG+ may be the one hiding them.
#[must_use]
pub fn due(event: &Event, names: Names, (now, today): (i64, &str), since: i64) -> bool {
    if event.tcg_plus_event_id.is_none() || event.date.as_str() >= today {
        return false;
    }
    let Some(read) = last_read(event) else {
        return true;
    };
    if names == Names::Missing && read < since {
        return true;
    }
    let Some(end) = unix_of_utc_stamp(&format!("{} 23:59:59", event.date)) else {
        return false;
    };
    let late = event.placement.is_none() && now < end + RUNS_LATE;
    read < end || late || (now - read >= DAY && read < end + SETTLES_AFTER)
}

/// Whether event `event`, which the person just opened, is read again at `now`: its last read is a day old.
#[must_use]
pub fn due_when_opened(event: &Event, now: i64) -> bool {
    event.tcg_plus_event_id.is_some() && last_read(event).is_none_or(|read| now - read >= DAY)
}

/// When the event was last read from TCG+ (Unix seconds); none when it never was or the stamp can't be read.
fn last_read(event: &Event) -> Option<i64> {
    event.refreshed_at.as_deref().and_then(unix_of_utc_stamp)
}

#[cfg(test)]
mod tests {
    use timtapper_clock::unix_of_utc_stamp;
    use timtapper_events::{Event, EventType, Source};

    use super::{Names, due, due_when_opened};

    const TODAY: &str = "2026-12-27";

    fn at(stamp: &str) -> i64 {
        unix_of_utc_stamp(stamp).expect("a stamp")
    }

    fn event(date: &str, read: Option<&str>) -> Event {
        Event {
            id: 1,
            name: String::new(),
            event_type: EventType::from_key("locals").expect("a type"),
            date: date.into(),
            leader: None,
            notes: String::new(),
            store: String::new(),
            rounds: Vec::new(),
            placement: None,
            players: None,
            dropped: false,
            finished: true,
            set_code: None,
            source: Source::TcgPlus,
            tcg_plus_event_id: Some(11),
            refreshed_at: read.map(str::to_owned),
            user_set: std::collections::BTreeSet::new(),
        }
    }

    /// Whether an event with names is due at noon of [`TODAY`].
    fn due_at_noon(event: &Event) -> bool {
        due(event, Names::Known, (at("2026-12-27 12:00:00"), TODAY), 0)
    }

    #[test]
    fn an_event_left_before_its_end_is_read_as_soon_as_its_day_is_over() {
        let mut left = event("2026-12-26", Some("2026-12-26 20:00:00"));
        left.placement = Some(3);
        assert!(
            due(&left, Names::Known, (at("2026-12-27 08:00:00"), TODAY), 0),
            "twelve hours later"
        );
        left.refreshed_at = Some("2026-12-27 08:00:00".into());
        assert!(!due_at_noon(&left), "read today");
        assert!(
            due(&left, Names::Known, (at("2026-12-28 08:00:00"), "2026-12-28"), 0),
            "daily after that"
        );
    }

    #[test]
    fn an_event_that_runs_past_midnight_is_read_until_its_result_is_in() {
        let mut late = event("2026-12-26", Some("2026-12-27 00:30:00"));
        assert!(due(&late, Names::Known, (at("2026-12-27 01:00:00"), TODAY), 0));
        assert!(
            !due(&late, Names::Known, (at("2026-12-27 13:00:00"), TODAY), 0),
            "noon at the latest"
        );
        late.placement = Some(3);
        assert!(!due(&late, Names::Known, (at("2026-12-27 01:00:00"), TODAY), 0));
    }

    #[test]
    fn an_event_is_settled_once_it_was_read_a_week_after_its_day() {
        assert!(
            due_at_noon(&event("2026-11-01", Some("2026-11-02 10:00:00"))),
            "never read since"
        );
        assert!(
            !due_at_noon(&event("2026-11-01", Some("2026-11-09 10:00:00"))),
            "settled"
        );
    }

    #[test]
    fn todays_and_hand_made_events_are_not_this_rules() {
        assert!(
            !due_at_noon(&event(TODAY, Some("2026-12-20 10:00:00"))),
            "the live check's"
        );
        let mut own = event("2026-12-20", None);
        own.tcg_plus_event_id = None;
        assert!(!due_at_noon(&own));
        assert!(!due_when_opened(&own, at("2026-12-27 12:00:00")));
    }

    /// Regression: events imported before 2.7.0 kept "Hidden player" for everyone until the person refreshed each.
    #[test]
    fn a_settled_event_with_no_names_is_read_once_more() {
        let moment = (at("2026-12-27 12:00:00"), TODAY);
        let since = at("2026-12-27 08:00:00");
        let old = event("2026-10-01", Some("2026-12-22 10:00:00"));
        assert!(due(&old, Names::Missing, moment, since));
        assert!(!due(&old, Names::Known, moment, since), "one with names is settled");
        let again = event("2026-10-01", Some("2026-12-27 08:05:00"));
        assert!(
            !due(&again, Names::Missing, moment, since),
            "TCG+ hides them: not asked for ever"
        );
    }

    #[test]
    fn a_settled_event_is_read_when_opened_at_most_daily() {
        let noon = at("2026-12-27 12:00:00");
        assert!(due_when_opened(&event("2026-10-01", Some("2026-12-20 10:00:00")), noon));
        assert!(!due_when_opened(
            &event("2026-10-01", Some("2026-12-27 10:00:00")),
            noon
        ));
    }
}
