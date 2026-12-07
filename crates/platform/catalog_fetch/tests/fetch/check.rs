/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:21.109392
+ Revised: 	2026/12/05 22:26:54.927658
*/

//! The daily check: not due, current (and asking again for missing release days), updated on a new set, and a
//! failure that leaves the state for the next start.

use timtapper_catalog::CHECK_INTERVAL_SECS;
use timtapper_catalog_fetch::{CheckOutcome, CheckState, DirPortraits, Updater};

use crate::{
    fakes::{FakeSource, FakeStore, record},
    update::bundled,
};

const NOW: i64 = 1_800_000_000;

#[tokio::test]
async fn a_check_made_less_than_a_day_ago_asks_nothing() {
    let dir = tempfile::tempdir().expect("dir");
    let portraits = DirPortraits::open(dir.path()).expect("folder");
    let mut source = FakeSource::new(&[]);
    source.sources = None;
    let shipped = bundled(&[]);
    let updater = Updater {
        source: &source,
        portraits: &portraits,
        bundled: &shipped,
    };
    let mut state = CheckState {
        checked: Some(NOW - CHECK_INTERVAL_SECS + 1),
        ..CheckState::default()
    };
    let outcome = updater.run_if_due(&mut FakeStore::default(), &mut state, NOW).await;
    assert_eq!(outcome, CheckOutcome::NotDue);
}

#[tokio::test]
async fn no_new_set_is_current_and_asks_again_only_for_undated_main_sets() {
    let dir = tempfile::tempdir().expect("dir");
    let portraits = DirPortraits::open(dir.path()).expect("folder");
    let source = FakeSource::new(&[]);
    let shipped = bundled(&[]);
    let updater = Updater {
        source: &source,
        portraits: &portraits,
        bundled: &shipped,
    };
    let mut store = FakeStore::default();
    store.leaders.insert("OP01-001".into(), record("OP01-001"));
    let mut state = CheckState::default();
    assert_eq!(
        updater.run_if_due(&mut store, &mut state, NOW).await,
        CheckOutcome::Current
    );
    assert_eq!(
        (state.checked, source.release_calls.get()),
        (Some(NOW), 1),
        "OP01 had no day"
    );
    assert_eq!(
        updater
            .run_if_due(&mut store, &mut state, NOW + CHECK_INTERVAL_SECS)
            .await,
        CheckOutcome::Current
    );
    assert_eq!(source.release_calls.get(), 1, "dated now: not asked again");
}

#[tokio::test]
async fn a_new_set_updates_the_catalogue_and_remembers_its_ids() {
    let dir = tempfile::tempdir().expect("dir");
    let portraits = DirPortraits::open(dir.path()).expect("folder");
    let mut source = FakeSource::new(&["OP02-001"]);
    source.sources = Some(["OP-01".to_owned(), "OP-02".to_owned()].into());
    let shipped = bundled(&[]);
    let updater = Updater {
        source: &source,
        portraits: &portraits,
        bundled: &shipped,
    };
    let mut state = CheckState::default();
    let outcome = updater.run_if_due(&mut FakeStore::default(), &mut state, NOW).await;
    assert!(
        matches!(outcome, CheckOutcome::Updated(ref r) if r.added == 1),
        "{outcome:?}"
    );
    assert_eq!(state.sources.len(), 2);
    assert_eq!(state.checked, Some(NOW));
}

#[tokio::test]
async fn a_failed_check_is_reported_and_retried_next_start() {
    let dir = tempfile::tempdir().expect("dir");
    let portraits = DirPortraits::open(dir.path()).expect("folder");
    let mut source = FakeSource::new(&[]);
    source.sources = None;
    let shipped = bundled(&[]);
    let updater = Updater {
        source: &source,
        portraits: &portraits,
        bundled: &shipped,
    };
    let mut state = CheckState::default();
    let outcome = updater.run_if_due(&mut FakeStore::default(), &mut state, NOW).await;
    assert!(
        matches!(outcome, CheckOutcome::Failed(ref m) if m.contains("offline")),
        "{outcome:?}"
    );
    assert_eq!(state, CheckState::default());
    let mut failing_update = FakeSource::new(&[]);
    failing_update.sources = Some(["OP-09".to_owned()].into());
    failing_update.leaders = None;
    let updater = Updater {
        source: &failing_update,
        portraits: &portraits,
        bundled: &shipped,
    };
    let outcome = updater.run_if_due(&mut FakeStore::default(), &mut state, NOW).await;
    assert!(matches!(outcome, CheckOutcome::Failed(_)) && state.checked.is_none());
}
