/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 00:49:29.524055
+ Revised: 	2026/12/23 00:59:27.720063
*/

//! The opponent's name of a round (item 47) as the store writes it: trimmed and read back, blank clears it, a name
//! past the limit is refused and changes nothing, and the suggestions' counts come from the stored rounds. Names are
//! fake.

use timtapper_events::{EventStore, NameCount, Refusal, RoundChange};

use crate::harness::{at, fresh, refusal, sample_event};

fn named(name: &str) -> RoundChange {
    RoundChange {
        opponent_name: Some(name.to_owned()),
        ..RoundChange::default()
    }
}

#[test]
fn a_typed_name_is_saved_trimmed_and_read_back() {
    let (_dir, mut store) = fresh();
    let ev = sample_event(&mut store);
    store.update_round(at(&ev, 1), &named("  Alex Tester ")).expect("saved");
    let round = &store.event(ev.id).expect("reads").rounds[0];
    assert_eq!(round.opponent_name.as_deref(), Some("Alex Tester"));
    assert!(round.user_set.is_empty(), "a hand-made round carries no marks");
}

#[test]
fn a_blank_name_clears_the_stored_one() {
    let (_dir, mut store) = fresh();
    let ev = sample_event(&mut store);
    store.update_round(at(&ev, 1), &named("Alex Tester")).expect("saved");
    store.update_round(at(&ev, 1), &named("  ")).expect("cleared");
    assert_eq!(store.event(ev.id).expect("reads").rounds[0].opponent_name, None);
}

#[test]
fn a_name_past_the_limit_is_refused_and_the_round_keeps_its_name() {
    let (_dir, mut store) = fresh();
    let ev = sample_event(&mut store);
    store.update_round(at(&ev, 1), &named("Alex Tester")).expect("saved");
    let too_long = "x".repeat(timtapper_events::OPPONENT_NAME_MAX + 1);
    let error = refusal(store.update_round(at(&ev, 1), &named(&too_long)));
    assert_eq!(error, Refusal::OpponentNameTooLong);
    assert_eq!(
        store.event(ev.id).expect("reads").rounds[0].opponent_name.as_deref(),
        Some("Alex Tester")
    );
}

#[test]
fn the_stored_names_come_with_their_round_counts_and_byes_stay_out() {
    let (_dir, mut store) = fresh();
    let ev = sample_event(&mut store);
    store.update_round(at(&ev, 1), &named("Alex Tester")).expect("saved");
    store.update_round(at(&ev, 2), &named("Alex Tester")).expect("saved");
    store.update_round(at(&ev, 3), &named("Sam")).expect("saved");
    let counts = store.opponent_names().expect("reads");
    assert!(counts.contains(&NameCount {
        name: "Alex Tester".into(),
        member: None,
        count: 2,
    }));
    assert!(counts.contains(&NameCount {
        name: "Sam".into(),
        member: None,
        count: 1,
    }));
    assert_eq!(counts.len(), 2, "rounds without a name are left out: {counts:?}");
}

#[test]
fn a_typed_name_survives_a_backup_and_a_restore() {
    let (_dir, mut store) = fresh();
    let ev = sample_event(&mut store);
    store.update_round(at(&ev, 1), &named("Alex Tester")).expect("saved");
    let file = timtapper_backup::export_backup(
        std::slice::from_ref(&store.event(ev.id).expect("reads")),
        &std::collections::BTreeMap::new(),
        "2026-12-23T10:00:00+00:00",
    )
    .expect("exports");
    let (_other_dir, mut other) = fresh();
    other.import_backup(&file).expect("restores");
    let restored = other.events().expect("reads");
    assert_eq!(restored[0].rounds[0].opponent_name.as_deref(), Some("Alex Tester"));
}
