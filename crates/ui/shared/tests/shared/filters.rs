/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 12:00:00.000000
+ Revised: 	2026/12/23 02:16:43.145451
*/

//! The filters each tab remembers: under the keys `timtapper_prefs` names (pinned here as the saved runs have them, so
//! a saved run still reads), and round-tripped per tab, so one tab's filters never show on the other.

use dioxus::prelude::*;
use timtapper_events::EventType;
use timtapper_prefs::{
    EVENTS_FILTER_LEADER, EVENTS_FILTER_QUERY, EVENTS_FILTER_SET, EVENTS_FILTER_TYPE, EVENTS_FILTERS_OPEN,
    STATS_FILTER_LEADER, STATS_FILTER_QUERY, STATS_FILTER_SET, STATS_FILTER_TYPE,
};
use timtapper_stats::Filters;
use timtapper_ui_shared::{
    FilterDropdowns, FilterScope, SettingsStore, remember_filters, remembered_filters,
    test_support::{Harness, Setup, render_with},
};

#[test]
fn every_remembered_key_keeps_the_name_a_saved_run_has() {
    let keys = [
        (EVENTS_FILTERS_OPEN, "events_filters_open"),
        (EVENTS_FILTER_LEADER, "events_filter_leader"),
        (EVENTS_FILTER_TYPE, "events_filter_type"),
        (EVENTS_FILTER_QUERY, "events_filter_query"),
        (EVENTS_FILTER_SET, "events_filter_set"),
        (STATS_FILTER_LEADER, "stats_filter_leader"),
        (STATS_FILTER_TYPE, "stats_filter_type"),
        (STATS_FILTER_QUERY, "stats_filter_query"),
        (STATS_FILTER_SET, "stats_filter_set"),
    ];
    for (constant, saved) in keys {
        assert_eq!(constant, saved);
    }
}

#[test]
fn filters_come_back_as_they_were_left_per_tab() {
    let setup = Setup::new();
    let left = Filters {
        query: "treasure".into(),
        event_type: Some(EventType::from_key("regional").expect("a known type")),
        ..Filters::default()
    };
    remember_filters(&*setup.settings, FilterScope::Events, &left).expect("saved");
    let back = remembered_filters(&*setup.settings, FilterScope::Events);
    assert_eq!(back.query, "treasure");
    assert_eq!(back.event_type, left.event_type);
    assert_eq!(
        remembered_filters(&*setup.settings, FilterScope::Stats),
        Filters::default()
    );
    assert_eq!(setup.settings.get("events_filter_query").as_deref(), Some("treasure"));
}

#[test]
fn remembering_filters_already_kept_writes_nothing() {
    let setup = Setup::new();
    let left = Filters {
        query: "treasure".into(),
        ..Filters::default()
    };
    remember_filters(&*setup.settings, FilterScope::Events, &left).expect("saved");
    let before = setup.settings.writes.get();
    remember_filters(&*setup.settings, FilterScope::Events, &left).expect("saved");
    assert_eq!(
        setup.settings.writes.get(),
        before,
        "no value changed, so none is written"
    );
}

#[test]
fn a_changed_filter_writes_only_its_own_setting() {
    let setup = Setup::new();
    let first = Filters {
        query: "treasure".into(),
        ..Filters::default()
    };
    remember_filters(&*setup.settings, FilterScope::Events, &first).expect("saved");
    let before = setup.settings.writes.get();
    let second = Filters {
        query: "treasure cup".into(),
        ..first
    };
    remember_filters(&*setup.settings, FilterScope::Events, &second).expect("saved");
    assert_eq!(setup.settings.writes.get(), before + 1);
    assert_eq!(
        setup.settings.get("events_filter_query").as_deref(),
        Some("treasure cup")
    );
}

#[test]
fn a_refused_save_is_reported_as_one_failure() {
    let setup = Setup::new();
    setup.settings.refuse.set(true);
    let changed = Filters {
        query: "treasure".into(),
        ..Filters::default()
    };
    let outcome = remember_filters(&*setup.settings, FilterScope::Events, &changed);
    assert_eq!(outcome, Err("disk full".into()));
}

fn dropdowns_page(setup: Setup) -> Element {
    rsx! { Harness { setup, FilterDropdowns { events: Vec::new(), filters: Filters::default(), on_change: |_: Filters| {} } } }
}

#[test]
fn the_leader_filter_is_a_button_that_opens_the_picker() {
    let html = render_with(dropdowns_page, Setup::new());
    let at = html.find("data-testid=\"filter-leader\"").expect("the field");
    let tag = html[..at].rfind('<').expect("its tag");
    assert!(html[tag..].starts_with("<button"), "{html}");
    assert!(
        html.contains("aria-haspopup=\"dialog\"") && html.contains("All leaders"),
        "{html}"
    );
}

#[test]
fn a_stage_is_remembered_as_its_label_and_an_old_plain_set_is_the_whole_set() {
    let setup = Setup::new();
    let staged = Filters {
        set_code: Some("OP18".into()),
        stage: Some(1),
        ..Filters::default()
    };
    remember_filters(&*setup.settings, FilterScope::Events, &staged).expect("saved");
    assert_eq!(setup.settings.get("events_filter_set").as_deref(), Some("OP18.1"));
    let back = remembered_filters(&*setup.settings, FilterScope::Events);
    assert_eq!((back.set_code.as_deref(), back.stage), (Some("OP18"), Some(1)));

    setup.settings.set("events_filter_set", "OP18").expect("saved");
    let old = remembered_filters(&*setup.settings, FilterScope::Events);
    assert_eq!((old.set_code.as_deref(), old.stage), (Some("OP18"), None));
}
