/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:27:46.221224
+ Revised: 	2026/12/21 14:27:46.221224
*/

//! Standings tables: saved per round, read back in TCG+'s order, replaced for one round only, gone with their event, and
//! kept whole when two players share a rank.

use timtapper_events::{EventStore, Refusal, StoreError};
use timtapper_storage::SqliteStore;

use super::harness::{gathered, own, row, store_in};

fn event_with_rounds(store: &mut SqliteStore) -> i64 {
    store.create_imported_event(&gathered(3)).expect("created").id
}

#[test]
fn a_saved_table_reads_back_in_the_order_tcg_plus_listed_it() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let id = event_with_rounds(&mut store);
    let rows = vec![row(1, 1, "First"), own(2, 2, "Second"), row(3, 3, "Third")];
    store.replace_standings(id, 2, &rows).expect("saved");
    assert_eq!(store.standings(id, 2).expect("reads"), rows);
}

#[test]
fn a_round_without_a_saved_table_reads_as_none() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let id = event_with_rounds(&mut store);
    assert!(store.standings(id, 1).expect("reads").is_empty());
}

#[test]
fn replacing_one_round_leaves_the_others_as_they_were() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let id = event_with_rounds(&mut store);
    store.replace_standings(id, 1, &[row(1, 1, "Old")]).expect("saved");
    store.replace_standings(id, 2, &[row(1, 1, "Kept")]).expect("saved");
    store.replace_standings(id, 1, &[own(1, 1, "New")]).expect("replaced");
    assert_eq!(store.standings(id, 1).expect("reads")[0].player_name, "New");
    assert_eq!(store.standings(id, 2).expect("reads")[0].player_name, "Kept");
}

#[test]
fn players_sharing_a_rank_are_each_kept() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let id = event_with_rounds(&mut store);
    let tied = vec![row(4, 4, "Tied A"), row(5, 4, "Tied B")];
    store.replace_standings(id, 3, &tied).expect("saved");
    assert_eq!(store.standings(id, 3).expect("reads").len(), 2);
}

#[test]
fn a_table_is_refused_for_an_event_that_does_not_exist() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let error = store
        .replace_standings(9_999, 1, &[row(1, 1, "X")])
        .expect_err("refused");
    assert_eq!(error, StoreError::Refused(Refusal::EventNotFound(9_999)));
}

#[test]
fn a_row_the_rules_refuse_is_refused_and_nothing_of_the_table_is_kept() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let id = event_with_rounds(&mut store);
    store.replace_standings(id, 1, &[row(1, 1, "Kept")]).expect("saved");
    let bad = vec![row(1, 1, "Fine"), row(2, 0, "Rank zero")];
    assert!(matches!(
        store.replace_standings(id, 1, &bad),
        Err(StoreError::Database(_))
    ));
    assert_eq!(
        store.standings(id, 1).expect("reads")[0].player_name,
        "Kept",
        "the old table stays"
    );
}

#[test]
fn a_table_goes_with_its_event() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let id = event_with_rounds(&mut store);
    store.replace_standings(id, 1, &[row(1, 1, "Gone")]).expect("saved");
    store.delete_event(id).expect("deleted");
    assert!(!store.all_standings().expect("reads").contains_key(&id));
}
