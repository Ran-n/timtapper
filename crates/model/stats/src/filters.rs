/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:02:26.624171
+ Revised: 	2026/12/07 00:53:35.648535
*/

//! Which events the stats and the events list count: by own leader, event type, set and a name search.

use timtapper_events::{Event, EventType};

/// What to keep; every field that is set must match. The default keeps everything.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Filters {
    /// Your leader's card code.
    pub own_leader: Option<String>,
    /// The event's tier.
    pub event_type: Option<EventType>,
    /// Text in the event's name, trimmed and case-insensitive (the events list's search field).
    pub query: String,
    /// The set the event was played in.
    pub set_code: Option<String>,
}

impl Filters {
    /// Whether anything is filtered out at all.
    #[must_use]
    pub fn active(&self) -> bool {
        self.own_leader.is_some()
            || self.event_type.is_some()
            || self.set_code.is_some()
            || !self.query.trim().is_empty()
    }

    /// What the filters pick, for the log: everything but the search text, which may hold an event's name (only
    /// whether there is one), e.g. `leader=OP01-001 type=locals set=- search=yes`.
    #[must_use]
    pub fn for_log(&self) -> String {
        format!(
            "leader={} type={} set={} search={}",
            self.own_leader.as_deref().unwrap_or("-"),
            self.event_type.map_or("-", EventType::key),
            self.set_code.as_deref().unwrap_or("-"),
            if self.query.trim().is_empty() { "no" } else { "yes" },
        )
    }

    /// Whether `event` passes.
    #[must_use]
    pub fn matches(&self, event: &Event) -> bool {
        let leader = event.leader.as_ref().map(|l| l.code.as_str());
        self.own_leader.as_deref().is_none_or(|own| leader == Some(own))
            && self.event_type.is_none_or(|t| event.event_type == t)
            && self
                .set_code
                .as_deref()
                .is_none_or(|set| event.set_code.as_deref() == Some(set))
            && fold(&event.name).contains(&fold(self.query.trim()))
    }
}

/// The events `filters` lets through, in their original order.
#[must_use]
pub fn filter_events<'a>(events: &'a [Event], filters: &Filters) -> Vec<&'a Event> {
    events.iter().filter(|ev| filters.matches(ev)).collect()
}

/// Case folding for the search, as Python's `str.casefold` does for the letters names hold.
fn fold(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .collect::<String>()
        .replace('ß', "ss")
}
