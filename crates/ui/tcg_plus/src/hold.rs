/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 01:46:20.602459
+ Revised: 	2026/12/27 06:08:11.329055
*/

//! When a followed event needs the app kept running out of sight: from an hour before it starts. An app opened in the
//! morning for an evening event would otherwise spend the day checking, and Android's daily limit, before round 1.

use std::collections::BTreeMap;

use timtapper_clock::unix_of_utc_stamp;

/// How long before its start an event is held for (seconds).
const EARLY: i64 = 60 * 60;

/// Whether a followed event needs the app kept running out of sight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hold {
    /// None does: the app may rest.
    Rest,
    /// One is near or under way.
    Keep,
}

/// The start of each event of today as TCG+ lists it, by stored id, in seconds on the local clock face.
#[derive(Debug, Default)]
pub(crate) struct Starts(BTreeMap<i64, i64>);

impl Starts {
    /// Notes that event `event` starts at `start` (`YYYY-MM-DD HH:MM:SS`, local); a text that is no time is left out.
    pub(crate) fn note(&mut self, event: i64, start: Option<&str>) {
        if let Some(at) = start.and_then(unix_of_utc_stamp) {
            self.0.insert(event, at);
        }
    }

    /// Keeps the app when any of `running` starts within the hour or has started, at `now` on the same clock face. One
    /// with no known start may be under way: it counts.
    pub(crate) fn hold(&self, running: &[i64], now: i64) -> Hold {
        let near = running
            .iter()
            .any(|event| self.0.get(event).is_none_or(|start| now >= start - EARLY));
        if near { Hold::Keep } else { Hold::Rest }
    }
}

#[cfg(test)]
mod tests {
    use super::{Hold, Starts};
    use timtapper_clock::unix_of_utc_stamp;

    fn at(time: &str) -> i64 {
        unix_of_utc_stamp(&format!("2026-12-27 {time}")).expect("a time")
    }

    #[test]
    fn an_event_is_held_from_an_hour_before_it_starts() {
        let mut starts = Starts::default();
        starts.note(7, Some("2026-12-27 18:00:00"));
        assert_eq!(starts.hold(&[7], at("09:00:00")), Hold::Rest);
        assert_eq!(starts.hold(&[7], at("17:00:00")), Hold::Keep);
        assert_eq!(starts.hold(&[7], at("22:00:00")), Hold::Keep);
        assert_eq!(starts.hold(&[], at("22:00:00")), Hold::Rest);
    }

    #[test]
    fn an_event_with_no_known_start_is_held() {
        let mut starts = Starts::default();
        starts.note(7, Some("soon"));
        assert_eq!(starts.hold(&[7], at("09:00:00")), Hold::Keep);
    }
}
