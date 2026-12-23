/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:02:26.624171
+ Revised: 	2026/12/23 02:16:36.539367
*/

//! Which events the stats and the events list count: by own leader, event type, set and stage, and a name search.
//! The stage of an event is worked out from the release dates by the catalogue, so it comes in from the caller
//! ([`filter_events`]); the stats functions take events already narrowed by it.

use timtapper_events::{Event, EventType, fold};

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
    /// The stage of that set (1 for OP18.1); `None` keeps every stage of the set.
    pub stage: Option<u32>,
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
    /// whether there is one), e.g. `leader=OP01-001 type=locals set=OP18 stage=1 search=yes`.
    #[must_use]
    pub fn for_log(&self) -> String {
        format!(
            "leader={} type={} set={} stage={} search={}",
            self.own_leader.as_deref().unwrap_or("-"),
            self.event_type.map_or("-", EventType::key),
            self.set_code.as_deref().unwrap_or("-"),
            self.stage.map_or_else(|| "-".to_owned(), |n| n.to_string()),
            if self.query.trim().is_empty() { "no" } else { "yes" },
        )
    }

    /// Whether `event` passes every field but the stage (see [`Self::stage_passes`]).
    #[must_use]
    pub fn matches(&self, event: &Event) -> bool {
        let leader = event.leader.as_ref().map(|l| l.code.as_str());
        self.own_leader.as_deref().is_none_or(|own| leader == Some(own))
            && self.event_type.is_none_or(|t| event.event_type == t)
            && self
                .set_code
                .as_deref()
                .is_none_or(|set| event.set_code.as_deref() == Some(set))
            && (fold(&event.name).contains(&fold(self.query.trim()))
                || fold(&event.store).contains(&fold(self.query.trim())))
    }

    /// Whether an event whose stage is `stage` passes the stage filter (every stage when none is picked).
    #[must_use]
    pub fn stage_passes(&self, stage: Option<u32>) -> bool {
        self.stage.is_none_or(|wanted| stage == Some(wanted))
    }
}

/// The events `filters` lets through, in their original order. `stage_of` gives each event's stage (`None` when it
/// has none), which only the stage filter reads.
#[must_use]
pub fn filter_events<'a>(
    events: &'a [Event],
    filters: &Filters,
    stage_of: impl Fn(&Event) -> Option<u32>,
) -> Vec<&'a Event> {
    events
        .iter()
        .filter(|ev| filters.matches(ev) && filters.stage_passes(stage_of(ev)))
        .collect()
}
