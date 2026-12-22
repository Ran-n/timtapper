/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 18:26:06.078758
+ Revised: 	2026/12/22 18:26:06.078758
*/

//! An imported event's finished state follows TCG+'s final results, except where the person reopened or finished it by
//! hand; the day rule never closes an imported event, which TCG+ closes (item 40).

use timtapper_events::{EventChange, EventStore};

use super::harness::{gathered, store_in};

#[test]
fn a_hand_reopen_survives_a_refresh_that_says_finished() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let event = gathered(1);
    let id = store.create_imported_event(&event).expect("created").id;
    assert!(
        store.event(id).expect("reads").finished,
        "TCG+'s final results finish it"
    );
    let reopen = EventChange {
        finished: Some(false),
        ..EventChange::default()
    };
    store.update_event(id, &reopen).expect("reopened by hand");
    let refreshed = store.merge_imported_event(id, &event).expect("refreshed");
    assert!(!refreshed.finished, "the person's reopen is kept");
}

#[test]
fn a_running_imported_event_from_yesterday_stays_open_past_the_day_rule() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let mut running = gathered(1);
    running.finished = false;
    running.date = "2000-01-01".into();
    let id = store.create_imported_event(&running).expect("created").id;
    assert_eq!(store.finish_past_events("2026-12-22").expect("day rule"), 0);
    assert!(
        !store.event(id).expect("reads").finished,
        "TCG+ has no final results yet"
    );
}
