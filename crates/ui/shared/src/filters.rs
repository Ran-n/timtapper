/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:53:20.848821
+ Revised: 	2026/12/25 18:00:00.785733
*/

//! The own-leader, event-type and set dropdowns (the Python app's (1.5.0) `ui/filters.py`), shared by the Events and
//! Stats tabs so both filter the same way, and the filters remembered between runs (each tab under its own keys).
//!
//! Options: your leaders that have events, most used first; every event type; the sets your events were played in,
//! newest first; each with an "all" option. A leader or set picked earlier stays listed after its last event is
//! deleted, so a filter still on shows its value rather than a blank field.

use std::collections::BTreeMap;

use dioxus::prelude::*;
use timtapper_catalog::{parse_stage_label, sort_set_codes, stage_count, stage_label, stage_on};
use timtapper_events::{Event, EventType};
use timtapper_i18n::{Translate, event_type_label, fill};
use timtapper_prefs::{
    EVENTS_FILTER_LEADER, EVENTS_FILTER_QUERY, EVENTS_FILTER_SET, EVENTS_FILTER_TYPE, STATS_FILTER_LEADER,
    STATS_FILTER_QUERY, STATS_FILTER_SET, STATS_FILTER_TYPE,
};
use timtapper_stats::{Filters, filter_events, own_leaders};

use crate::{Dropdown, IconView, SettingsStore, icons, use_appearance, use_release_dates};

/// The stage an event is in, from its set and date and the release days; `None` when it has no set or the stage can't
/// be worked out.
#[must_use]
pub fn event_stage(event: &Event, releases: &BTreeMap<String, String>) -> Option<u32> {
    let set = event.set_code.as_deref()?;
    stage_on(&event.date, set, releases)
}

/// The events `filters` keeps, each in its stage as of its date (the stage filter reads it).
#[must_use]
pub fn narrowed_events(events: &[Event], filters: &Filters, releases: &BTreeMap<String, String>) -> Vec<Event> {
    filter_events(events, filters, |event| event_stage(event, releases))
        .into_iter()
        .cloned()
        .collect()
}

mod leader;

use leader::LeaderField;

/// The value of an "all" option.
const ALL: &str = "all";

/// Which tab's filters: each tab remembers its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterScope {
    /// The Events tab's list.
    Events,
    /// The Stats tab.
    Stats,
}

impl FilterScope {
    /// The keys this tab's filters are remembered under (`timtapper_prefs`' constants, so every key is named once).
    fn keys(self) -> Keys {
        match self {
            Self::Events => Keys {
                leader: EVENTS_FILTER_LEADER,
                event_type: EVENTS_FILTER_TYPE,
                query: EVENTS_FILTER_QUERY,
                set: EVENTS_FILTER_SET,
            },
            Self::Stats => Keys {
                leader: STATS_FILTER_LEADER,
                event_type: STATS_FILTER_TYPE,
                query: STATS_FILTER_QUERY,
                set: STATS_FILTER_SET,
            },
        }
    }
}

/// The keys one tab's filters are remembered under.
#[derive(Clone, Copy)]
struct Keys {
    leader: &'static str,
    event_type: &'static str,
    query: &'static str,
    set: &'static str,
}

/// The filters `scope` was left with; none for a first run or a value that no longer reads.
#[must_use]
pub fn remembered_filters(settings: &dyn SettingsStore, scope: FilterScope) -> Filters {
    let keys = scope.keys();
    let text = |key: &str| settings.get(key).filter(|v| !v.is_empty());
    // a set is stored as its label: `OP18.1` is OP18's first stage, and an old plain `OP18` is the whole set
    let (set_code, stage) = text(keys.set).map_or((None, None), |label| {
        let (set, stage) = parse_stage_label(&label);
        (Some(set), stage)
    });
    Filters {
        own_leader: text(keys.leader),
        event_type: text(keys.event_type).and_then(|k| EventType::from_key(&k)),
        query: text(keys.query).unwrap_or_default(),
        set_code,
        stage,
    }
}

/// Remembers `filters` for `scope`. Only a value that differs from the one kept is written, so a change to one filter
/// writes one setting.
///
/// # Errors
/// The first setting that couldn't be saved.
pub fn remember_filters(settings: &dyn SettingsStore, scope: FilterScope, filters: &Filters) -> Result<(), String> {
    let keys = scope.keys();
    let set = filters
        .set_code
        .as_deref()
        .map(|code| stage_label(code, filters.stage))
        .unwrap_or_default();
    let parts = [
        (keys.leader, filters.own_leader.as_deref().unwrap_or_default()),
        (
            keys.event_type,
            filters.event_type.map(EventType::key).unwrap_or_default(),
        ),
        (keys.query, filters.query.as_str()),
        (keys.set, set.as_str()),
    ];
    parts
        .into_iter()
        .filter(|(key, value)| settings.get(key).as_deref().unwrap_or_default() != *value)
        .try_for_each(|(key, value)| settings.set(key, value))
}

/// `options` with `picked` at the end when it isn't among them.
fn with_picked(mut options: Vec<String>, picked: Option<&String>) -> Vec<String> {
    if let Some(picked) = picked
        && !options.contains(picked)
    {
        options.push(picked.clone());
    }
    options
}

/// One row of pills: your leader, the event type and the set, each named while it filters nothing and showing its value,
/// filled, once picked; then a button that clears them. A change reports the new filters upwards.
#[component]
pub fn FilterDropdowns(events: Vec<Event>, filters: Filters, on_change: EventHandler<Filters>) -> Element {
    let leader_codes = with_picked(own_leaders(&events), filters.own_leader.as_ref());
    let releases = use_release_dates();
    let codes = sort_set_codes(events.iter().filter_map(|e| e.set_code.as_deref()));
    let picked = filters.set_code.as_deref().map(|code| stage_label(code, filters.stage));
    let set_labels = with_picked(set_labels(&codes, &releases), picked.as_ref());
    let any = filters.own_leader.is_some() || filters.event_type.is_some() || filters.set_code.is_some();
    let clear = use_appearance().tr("Clear filters");
    let cleared = Filters {
        query: filters.query.clone(),
        ..Filters::default()
    };
    rsx! {
        div { class: "pills", "data-testid": "filter-dropdowns",
            LeaderField { codes: leader_codes, filters: filters.clone(), on_change }
            TypeField { filters: filters.clone(), on_change }
            SetField { labels: set_labels, filters, on_change }
            if any {
                button { r#type: "button", class: "pill-clear", title: "{clear}", "aria-label": "{clear}",
                    "data-testid": "filters-clear",
                    onclick: move |_| on_change.call(cleared.clone()),
                    IconView { icon: icons::CLOSE, size: 18.0 }
                }
            }
        }
    }
}

/// Each set, then its stages under it (`OP18`, `OP18.1`, `OP18.2`), from the release dates.
fn set_labels(codes: &[String], releases: &BTreeMap<String, String>) -> Vec<String> {
    codes
        .iter()
        .flat_map(|code| {
            let stages = stage_count(code, releases).unwrap_or(0);
            std::iter::once(code.clone()).chain((1..=stages).map(|n| stage_label(code, Some(n))))
        })
        .collect()
}

/// "3 of 5 events": how many events a tab's filters keep.
#[must_use]
pub fn events_shown(tr: Translate<'_>, shown: usize, total: usize) -> String {
    let text = if total == 1 {
        tr("{shown} of 1 event")
    } else {
        tr("{shown} of {total} events")
    };
    fill(&text, &[("shown", &shown.to_string()), ("total", &total.to_string())])
}

/// The classes of a field drawn as a pill: `resting` is its text while it changes nothing, and with none it is filled.
#[must_use]
pub const fn pill_class(resting: Option<&str>) -> &'static str {
    match resting {
        Some(_) => "pill-field",
        None => "pill-field picked",
    }
}

/// The event type's dropdown.
#[component]
fn TypeField(filters: Filters, on_change: EventHandler<Filters>) -> Element {
    let appearance = use_appearance();
    let tr = |s: &str| appearance.tr(s);
    let types = appearance.with_tr(|t| {
        EventType::ALL
            .iter()
            .map(|k| ((*k).to_owned(), event_type_label(t, k)))
            .collect::<Vec<_>>()
    });
    let options = std::iter::once((ALL.to_owned(), tr("All event types")))
        .chain(types)
        .collect();
    let resting = filters.event_type.is_none().then(|| tr("Event type"));
    let value = filters.event_type.map_or(ALL, EventType::key).to_owned();
    rsx! {
        Dropdown { label: tr("Event type"), value, options, testid: "filter-type",
            class: pill_class(resting.as_deref()), resting,
            on_change: move |v: String| on_change.call(Filters { event_type: EventType::from_key(&v), ..filters.clone() }),
        }
    }
}

/// The set's dropdown.
#[component]
fn SetField(labels: Vec<String>, filters: Filters, on_change: EventHandler<Filters>) -> Element {
    let appearance = use_appearance();
    let tr = |s: &str| appearance.tr(s);
    let options = std::iter::once((ALL.to_owned(), tr("All sets")))
        .chain(labels.into_iter().map(|label| (label.clone(), label)))
        .collect();
    let value = filters
        .set_code
        .as_deref()
        .map_or_else(|| ALL.to_owned(), |code| stage_label(code, filters.stage));
    let resting = filters.set_code.is_none().then(|| tr("Set"));
    rsx! {
        Dropdown { label: tr("Set"), value, options, testid: "filter-set",
            class: pill_class(resting.as_deref()), resting,
            on_change: move |v: String| {
                let (set_code, stage) = if v == ALL {
                    (None, None)
                } else {
                    let (set, stage) = parse_stage_label(&v);
                    (Some(set), stage)
                };
                on_change.call(Filters { set_code, stage, ..filters.clone() });
            },
        }
    }
}
