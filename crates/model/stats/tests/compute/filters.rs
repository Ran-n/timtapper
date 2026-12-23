/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:02:26.993127
+ Revised: 	2026/12/23 02:16:37.889809
*/

//! Event filters: leader, type, set and the name search.

use proptest::prelude::*;
use timtapper_events::{Event, EventType};
use timtapper_stats::{Filters, filter_events, summarize};

use crate::builders::{L, W, ev, leader, of_type, won_lost};

fn no_stage(_: &Event) -> Option<u32> {
    None
}

fn named(id: i64, name: &str) -> Event {
    Event {
        source: timtapper_events::Source::Manual,
        tcg_plus_event_id: None,
        refreshed_at: None,
        user_set: std::collections::BTreeSet::default(),
        name: name.into(),
        ..ev(id, vec![])
    }
}

#[test]
fn filters_match_leader_type_and_name() {
    let e = named(1, "Sunday Locals");
    let query = |q: &str| Filters {
        query: q.into(),
        ..Filters::default()
    };
    let of = |key: &str| Filters {
        event_type: Some(of_type(key)),
        ..Filters::default()
    };
    let own = |n| Filters {
        own_leader: Some(leader(n).code),
        ..Filters::default()
    };
    assert!(Filters::default().matches(&e) && !Filters::default().active());
    assert!(query("  sunday ").matches(&e), "trimmed, case-insensitive");
    assert!(!query("regional").matches(&e));
    assert!(of("locals").matches(&e) && !of("treasure_cup").matches(&e));
    assert!(own(1).matches(&e) && !own(99).matches(&e));
    assert!(query("x").active() && of("treasure_cup").active() && own(1).active());
    assert!(!query("   ").active());
}

#[test]
fn filtering_keeps_the_order() {
    let evs: Vec<Event> = ["Locals A", "Online", "Locals B"]
        .iter()
        .zip(1..)
        .map(|(n, id)| named(id, n))
        .collect();
    let f = Filters {
        query: "locals".into(),
        ..Filters::default()
    };
    let names: Vec<&str> = filter_events(&evs, &f, no_stage)
        .iter()
        .map(|e| e.name.as_str())
        .collect();
    assert_eq!(names, ["Locals A", "Locals B"]);
}

#[test]
fn filters_by_set() {
    let a = Event {
        source: timtapper_events::Source::Manual,
        tcg_plus_event_id: None,
        refreshed_at: None,
        user_set: std::collections::BTreeSet::default(),
        set_code: Some("OP16".into()),
        ..ev(1, vec![])
    };
    let b = Event {
        source: timtapper_events::Source::Manual,
        tcg_plus_event_id: None,
        refreshed_at: None,
        user_set: std::collections::BTreeSet::default(),
        set_code: Some("OP15".into()),
        ..ev(2, vec![])
    };
    let evs = [a.clone(), b];
    let f = Filters {
        set_code: Some("OP16".into()),
        ..Filters::default()
    };
    assert_eq!(filter_events(&evs, &f, no_stage), [&a]);
    assert!(f.active());
}

#[test]
fn the_search_folds_case_beyond_ascii() {
    let f = Filters {
        query: "STRASSE".into(),
        ..Filters::default()
    };
    assert!(f.matches(&named(1, "Große Straße cup")));
    let accent = Filters {
        query: "LIÑA".into(),
        ..Filters::default()
    };
    assert!(accent.matches(&named(2, "En liña #7")));
}

proptest! {
    #[test]
    fn filtering_is_an_ordered_subset_that_all_match(names in prop::collection::vec(".{0,12}", 0..12), q in ".{0,4}") {
        let evs: Vec<Event> = names.iter().zip(1..).map(|(n, id)| named(id, n)).collect();
        let f = Filters { query: q, ..Filters::default() };
        let out = filter_events(&evs, &f, no_stage);
        prop_assert!(out.iter().all(|e| f.matches(e)));
        let expected: Vec<&Event> = evs.iter().filter(|e| f.matches(e)).collect();
        prop_assert_eq!(out, expected);
        prop_assert_eq!(filter_events(&evs, &Filters::default(), no_stage).len(), evs.len());
    }

    #[test]
    fn summarizing_with_filters_is_summarizing_the_filtered_events(
        specs in prop::collection::vec((1u32..=3, prop::bool::ANY, prop::collection::vec(prop::bool::ANY, 0..5)), 0..8),
        own in prop_oneof![Just(None), Just(Some(1u32)), Just(Some(2))],
        kind in prop_oneof![Just(None), Just(Some("locals")), Just(Some("regional"))],
    ) {
        let events: Vec<Event> = specs.iter().zip(1..).map(|((who, regional, results), id)| Event {
            source: timtapper_events::Source::Manual, tcg_plus_event_id: None, refreshed_at: None, user_set: std::collections::BTreeSet::default(),
            leader: Some(leader(*who)),
            event_type: of_type(if *regional { "regional" } else { "locals" }),
            ..ev(id, (1..).zip(results).map(|(no, won)| won_lost(no, 4 + no % 3, if *won { W } else { L })).collect())
        }).collect();
        let f = Filters {
            own_leader: own.map(|n| leader(n).code),
            event_type: kind.map(of_type),
            ..Filters::default()
        };
        let kept: Vec<Event> = filter_events(&events, &f, no_stage).into_iter().cloned().collect();
        prop_assert_eq!(summarize(&events, &f), summarize(&kept, &Filters::default()));
    }
}

#[test]
fn the_log_names_what_is_picked_but_never_the_search_text() {
    let picked = Filters {
        own_leader: Some("OP01-001".into()),
        event_type: EventType::from_key("locals"),
        query: "Sunday at Ana's".into(),
        set_code: None,
        stage: None,
    };
    assert_eq!(picked.for_log(), "leader=OP01-001 type=locals set=- stage=- search=yes");
    assert_eq!(Filters::default().for_log(), "leader=- type=- set=- stage=- search=no");
}

#[test]
fn the_name_search_ignores_accents_and_the_dot_of_a_capital_i() {
    let query = |q: &str| Filters {
        query: q.into(),
        ..Filters::default()
    };
    assert!(query("izmir").matches(&named(1, "İzmir Locals")), "a dotted capital I");
    assert!(query("dvorak").matches(&named(1, "Dvořák Cup")), "a caron");
    assert!(query("sabado").matches(&named(1, "Sábado")), "an acute");
    assert!(query("nguyen").matches(&named(1, "Nguyễn Open")), "a Vietnamese vowel");
    assert!(!query("dvorok").matches(&named(1, "Dvořák Cup")));
}

#[test]
fn a_set_without_a_stage_keeps_every_stage_and_a_stage_keeps_only_its_own() {
    let main = Event {
        set_code: Some("OP18".into()),
        ..ev(1, vec![])
    };
    let first = Event {
        set_code: Some("OP18".into()),
        ..ev(2, vec![])
    };
    let evs = [main.clone(), first.clone()];
    let stage_of = |e: &Event| Some(u32::from(e.id == 2));
    let whole = Filters {
        set_code: Some("OP18".into()),
        ..Filters::default()
    };
    assert_eq!(
        filter_events(&evs, &whole, stage_of),
        [&main, &first],
        "OP18 is the whole set"
    );
    let one = Filters {
        stage: Some(1),
        ..whole.clone()
    };
    assert_eq!(filter_events(&evs, &one, stage_of), [&first], "OP18.1 is stage 1 only");
    assert!(one.active());
    let two = Filters {
        stage: Some(2),
        ..whole
    };
    assert!(filter_events(&evs, &two, stage_of).is_empty());
}
