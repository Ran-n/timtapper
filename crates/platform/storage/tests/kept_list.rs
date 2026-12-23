/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 23:32:39.059294
+ Revised: 	2026/12/23 00:14:26.043842
*/
//! The kept TCG+ list (item 35): a tab is kept whole and read back in order with TCG+'s total and read time, a refresh
//! replaces it, an event listed twice is refused with nothing changed, sign-out forgets both tabs, and a fresh
//! database and a 0006 upgrade both carry the tables.

#![cfg(not(target_arch = "wasm32"))] // files on disk; the browser's storage has its own test

use tempfile::TempDir;
use timtapper_storage::{KeptEvent, KeptTab, SharedStore, SqliteStore};

const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/python-0006.db");
const AT: &str = "2026-12-22 18:04";

fn shared() -> (TempDir, SharedStore) {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("timtapper.db");
    let store = SqliteStore::open_or_create(&path).expect("opens");
    (dir, SharedStore::new(store))
}

/// A tab of the kept list: its events, TCG+'s total and the read time.
fn tab_of(events: &[KeptEvent], total: Option<u32>, at: &str) -> KeptTab {
    KeptTab {
        events: events.to_vec(),
        total,
        refreshed_at: Some(at.to_owned()),
    }
}

fn event(tcg_id: i64, title: &str) -> KeptEvent {
    KeptEvent {
        tcg_id,
        series_title: Some(title.to_owned()),
        organiser: Some("Sample Store".to_owned()),
        start: Some("2026-12-01T10:00:00".to_owned()),
    }
}

#[test]
fn a_new_database_has_an_empty_kept_list_that_never_was_read() {
    let (_dir, store) = shared();
    assert_eq!(store.kept_tab(1).expect("reads"), KeptTab::default());
    assert_eq!(store.kept_tab(3).expect("reads"), KeptTab::default());
}

#[test]
fn a_tab_reads_back_in_order_with_its_total_and_read_time() {
    let (_dir, store) = shared();
    let kept = vec![event(30, "Third"), event(10, "First"), event(20, "Second")];
    store
        .replace_kept_tab(3, &tab_of(&kept, Some(355), AT))
        .expect("writes");
    let back = store.kept_tab(3).expect("reads");
    assert_eq!(back.events, kept);
    assert_eq!(back.total, Some(355));
    assert_eq!(back.refreshed_at.as_deref(), Some(AT));
    assert_eq!(
        store.kept_tab(1).expect("reads"),
        KeptTab::default(),
        "tabs are kept apart"
    );
}

#[test]
fn a_replace_takes_the_whole_tab_and_a_missing_total_is_kept_as_none() {
    let (_dir, store) = shared();
    store
        .replace_kept_tab(3, &tab_of(&[event(1, "Old"), event(2, "Older")], Some(2), AT))
        .expect("writes");
    store
        .replace_kept_tab(3, &tab_of(&[event(3, "New")], None, "2026-12-23 09:00"))
        .expect("replaces");
    let back = store.kept_tab(3).expect("reads");
    assert_eq!(back.events, vec![event(3, "New")]);
    assert_eq!(back.total, None);
    assert_eq!(back.refreshed_at.as_deref(), Some("2026-12-23 09:00"));
}

#[test]
fn an_event_listed_twice_is_refused_and_nothing_changes() {
    let (_dir, store) = shared();
    store
        .replace_kept_tab(1, &tab_of(&[event(5, "Kept")], Some(1), AT))
        .expect("writes");
    let twice = [event(7, "Fine"), event(7, "Again")];
    assert!(
        store
            .replace_kept_tab(1, &tab_of(&twice, Some(2), "2026-12-23 09:00"))
            .is_err()
    );
    let back = store.kept_tab(1).expect("reads");
    assert_eq!(back.events, vec![event(5, "Kept")]);
    assert_eq!(back.refreshed_at.as_deref(), Some(AT));
}

#[test]
fn a_tab_tcg_plus_does_not_keep_is_refused() {
    let (_dir, store) = shared();
    assert!(
        store
            .replace_kept_tab(2, &tab_of(&[event(9, "Lottery")], None, AT))
            .is_err()
    );
}

#[test]
fn sign_out_forgets_both_tabs() {
    let (_dir, store) = shared();
    store
        .replace_kept_tab(1, &tab_of(&[event(1, "Entered")], Some(1), AT))
        .expect("writes");
    store
        .replace_kept_tab(3, &tab_of(&[event(2, "Past")], Some(1), AT))
        .expect("writes");
    store.clear_kept_list().expect("clears");
    assert_eq!(store.kept_tab(1).expect("reads"), KeptTab::default());
    assert_eq!(store.kept_tab(3).expect("reads"), KeptTab::default());
}

#[test]
fn a_python_0006_database_upgrades_with_an_empty_kept_list() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("timtapper.db");
    std::fs::copy(FIXTURE, &path).expect("copy the fixture");
    let store = SharedStore::new(SqliteStore::open(&path).expect("upgrades"));
    assert_eq!(store.kept_tab(3).expect("reads"), KeptTab::default());
    store
        .replace_kept_tab(3, &tab_of(&[event(4, "After upgrade")], Some(1), AT))
        .expect("writes");
    assert_eq!(
        store.kept_tab(3).expect("reads").events,
        vec![event(4, "After upgrade")]
    );
}

#[test]
fn a_tab_written_without_its_read_time_is_refused_and_nothing_changes() {
    let (_dir, store) = shared();
    store
        .replace_kept_tab(1, &tab_of(&[event(1, "Kept")], Some(1), AT))
        .expect("writes");
    let undated = KeptTab {
        events: vec![event(2, "Undated")],
        total: Some(1),
        refreshed_at: None,
    };
    assert!(store.replace_kept_tab(1, &undated).is_err());
    assert_eq!(store.kept_tab(1).expect("reads").events, vec![event(1, "Kept")]);
}
