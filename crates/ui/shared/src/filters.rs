/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:53:20.848821
+ Revised: 	2026/12/15 15:01:55.711527
*/

//! The own-leader, event-type and set dropdowns (the Python app's (1.5.0) `ui/filters.py`), shared by the Events and
//! Stats tabs so both filter the same way, and the filters remembered between runs (each tab under its own keys).
//!
//! Options: your leaders that have events, most used first; every event type; the sets your events were played in,
//! newest first; each with an "all" option. A leader or set picked earlier stays listed after its last event is
//! deleted, so a filter still on shows its value rather than a blank field.

use dioxus::prelude::*;
use timtapper_catalog::sort_set_codes;
use timtapper_events::{Event, EventType};
use timtapper_i18n::event_type_label;
use timtapper_prefs::{
    EVENTS_FILTER_LEADER, EVENTS_FILTER_QUERY, EVENTS_FILTER_SET, EVENTS_FILTER_TYPE, STATS_FILTER_LEADER,
    STATS_FILTER_QUERY, STATS_FILTER_SET, STATS_FILTER_TYPE,
};
use timtapper_stats::{Filters, own_leaders};

use crate::{IconView, LeaderPortrait, SettingsStore, icons, use_appearance, use_leaders};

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
    Filters {
        own_leader: text(keys.leader),
        event_type: text(keys.event_type).and_then(|k| EventType::from_key(&k)),
        query: text(keys.query).unwrap_or_default(),
        set_code: text(keys.set),
    }
}

/// Remembers `filters` for `scope`. Only a value that differs from the one kept is written, so a change to one filter
/// writes one setting.
///
/// # Errors
/// The first setting that couldn't be saved.
pub fn remember_filters(settings: &dyn SettingsStore, scope: FilterScope, filters: &Filters) -> Result<(), String> {
    let keys = scope.keys();
    let parts = [
        (keys.leader, filters.own_leader.as_deref().unwrap_or_default()),
        (
            keys.event_type,
            filters.event_type.map(EventType::key).unwrap_or_default(),
        ),
        (keys.query, filters.query.as_str()),
        (keys.set, filters.set_code.as_deref().unwrap_or_default()),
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

/// The three dropdowns; a change reports the new filters upwards.
#[component]
pub fn FilterDropdowns(events: Vec<Event>, filters: Filters, on_change: EventHandler<Filters>) -> Element {
    let leader_codes = with_picked(own_leaders(&events), filters.own_leader.as_ref());
    let set_codes = with_picked(
        sort_set_codes(events.iter().filter_map(|e| e.set_code.as_deref())),
        filters.set_code.as_ref(),
    );
    rsx! {
        div { class: "filters", "data-testid": "filter-dropdowns",
            LeaderField { codes: leader_codes, filters: filters.clone(), on_change }
            TypeField { filters: filters.clone(), on_change }
            SetField { codes: set_codes, filters, on_change }
        }
    }
}

/// Your leader's dropdown, with the chosen leader's portrait beside it.
#[component]
fn LeaderField(codes: Vec<String>, filters: Filters, on_change: EventHandler<Filters>) -> Element {
    let appearance = use_appearance();
    let leaders = use_leaders();
    let tr = |s: &str| appearance.tr(s);
    let picked_leader = filters.own_leader.as_ref().and_then(|c| leaders.get(c)).cloned();
    let picked = |value: &str| (value != ALL).then(|| value.to_owned());
    let f1 = filters.clone();
    rsx! {
        label { class: "field dense", "data-testid": "filter-leader",
            span { class: "field-label", {tr("Your leader")} }
            if let Some(leader) = picked_leader {
                LeaderPortrait { leader, size: 28.0 }
            } else {
                IconView { icon: icons::GROUPS_OUTLINED, size: 22.0, color: "var(--fg-muted)" }
            }
            select {
                "aria-label": tr("Your leader"),
                onchange: move |e| on_change.call(Filters { own_leader: picked(&e.value()), ..f1.clone() }),
                option { value: ALL, selected: filters.own_leader.is_none(), {tr("All leaders")} }
                for code in codes {
                    option { value: "{code}", selected: filters.own_leader.as_ref() == Some(&code),
                        {leaders.get(&code).map_or_else(|| code.clone(), timtapper_catalog::Leader::label)}
                    }
                }
            }
        }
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
    let f2 = filters.clone();
    rsx! {
        label { class: "field dense", "data-testid": "filter-type",
            span { class: "field-label", {tr("Event type")} }
            select {
                "aria-label": tr("Event type"),
                onchange: move |e| on_change.call(Filters { event_type: EventType::from_key(&e.value()), ..f2.clone() }),
                option { value: ALL, selected: filters.event_type.is_none(), {tr("All event types")} }
                for (key, label) in types {
                    option { value: "{key}", selected: filters.event_type.map(EventType::key) == Some(key.as_str()), "{label}" }
                }
            }
        }
    }
}

/// The set's dropdown.
#[component]
fn SetField(codes: Vec<String>, filters: Filters, on_change: EventHandler<Filters>) -> Element {
    let appearance = use_appearance();
    let tr = |s: &str| appearance.tr(s);
    let picked = |value: &str| (value != ALL).then(|| value.to_owned());
    let f3 = filters.clone();
    rsx! {
        label { class: "field dense", "data-testid": "filter-set",
            span { class: "field-label", {tr("Set")} }
            select {
                "aria-label": tr("Set"),
                onchange: move |e| on_change.call(Filters { set_code: picked(&e.value()), ..f3.clone() }),
                option { value: ALL, selected: filters.set_code.is_none(), {tr("All sets")} }
                for code in codes {
                    option { value: "{code}", selected: filters.set_code.as_ref() == Some(&code), "{code}" }
                }
            }
        }
    }
}
