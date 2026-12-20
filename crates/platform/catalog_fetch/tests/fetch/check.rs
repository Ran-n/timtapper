/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:21.109392
+ Revised: 	2026/12/20 17:15:18.674760
*/

//! The daily check: not due, current (and asking again for missing release days), updated on a new set, and a
//! failure that leaves the state for the next start, and a portrait that didn't download fetched the next day.

use timtapper_catalog::CHECK_INTERVAL_SECS;
use timtapper_catalog_fetch::{CheckOutcome, CheckState, DirPortraits, PORTRAIT_RETRIES, Updater};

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
        CheckOutcome::Current { written: true },
        "OP01's day was found: the screens redraw"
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
        CheckOutcome::Current { written: false }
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

/// Two new leaders in a new set, the second one's portrait failing.
fn source_with_a_broken_portrait() -> FakeSource {
    let mut source = FakeSource::new(&["OP02-001", "OP02-002"]);
    source.sources = Some(["OP-01".to_owned(), "OP-02".to_owned()].into());
    source.broken_images = vec!["OP02-002".into()];
    source
}

#[tokio::test]
async fn a_portrait_that_didnt_download_waits_for_the_next_daily_check() {
    let dir = tempfile::tempdir().expect("dir");
    let portraits = DirPortraits::open(dir.path()).expect("folder");
    let source = source_with_a_broken_portrait();
    let shipped = bundled(&[]);
    let (mut store, mut state) = (FakeStore::default(), CheckState::default());
    let updater = Updater {
        source: &source,
        portraits: &portraits,
        bundled: &shipped,
    };
    let outcome = updater.run_if_due(&mut store, &mut state, NOW).await;
    assert!(
        matches!(outcome, CheckOutcome::Updated(ref r) if r.failed_portraits == 1),
        "{outcome:?}"
    );
    assert_eq!(
        (state.checked, state.sources.len(), state.portrait_retries),
        (Some(NOW), 0, 1),
        "checked today; the sets unrecorded, so tomorrow syncs again"
    );
    let later = updater.run_if_due(&mut store, &mut state, NOW + 60).await;
    assert_eq!(later, CheckOutcome::NotDue, "not again at every start");
    state.portrait_retries = PORTRAIT_RETRIES;
    let last = NOW + CHECK_INTERVAL_SECS;
    updater.run_if_due(&mut store, &mut state, last).await;
    assert_eq!(
        (state.sources.len(), state.portrait_retries),
        (2, 0),
        "after the last retry the sets count as covered: no daily sync for a portrait gone for good"
    );
}

#[tokio::test]
async fn the_next_daily_check_fetches_only_the_missing_portrait() {
    let dir = tempfile::tempdir().expect("dir");
    let portraits = DirPortraits::open(dir.path()).expect("folder");
    let mut source = source_with_a_broken_portrait();
    let shipped = bundled(&[]);
    let (mut store, mut state) = (FakeStore::default(), CheckState::default());
    Updater {
        source: &source,
        portraits: &portraits,
        bundled: &shipped,
    }
    .run_if_due(&mut store, &mut state, NOW)
    .await;
    source.broken_images.clear();
    source.images_asked.borrow_mut().clear();
    let tomorrow = NOW + CHECK_INTERVAL_SECS;
    let updater = Updater {
        source: &source,
        portraits: &portraits,
        bundled: &shipped,
    };
    let outcome = updater.run_if_due(&mut store, &mut state, tomorrow).await;
    assert!(
        matches!(outcome, CheckOutcome::Updated(ref r) if r.failed_portraits == 0),
        "{outcome:?}"
    );
    assert_eq!(
        *source.images_asked.borrow(),
        ["OP02-002"],
        "only the missing one again"
    );
    assert_eq!((state.checked, state.sources.len()), (Some(tomorrow), 2));
}

#[tokio::test]
async fn a_set_still_without_a_day_is_no_new_release_day() {
    let dir = tempfile::tempdir().expect("dir");
    let portraits = DirPortraits::open(dir.path()).expect("folder");
    let mut source = FakeSource::new(&[]);
    // Limitless TCG lists OP01 only; the catalogue's OP02 stays undated
    source.releases = Some([("OP01".to_owned(), "2022-12-02".to_owned())].into());
    let shipped = bundled(&[]);
    let updater = Updater {
        source: &source,
        portraits: &portraits,
        bundled: &shipped,
    };
    let mut store = FakeStore::default();
    store.leaders.insert("OP02-001".into(), record("OP02-001"));
    store.releases.insert("OP01".into(), "2022-12-02".into());
    let outcome = updater.run_if_due(&mut store, &mut CheckState::default(), NOW).await;
    assert_eq!(outcome, CheckOutcome::Current { written: false });
    assert_eq!(source.release_calls.get(), 1, "asked, but OP02 has no day yet");
}

#[tokio::test]
async fn a_pending_resync_syncs_every_leader_though_no_set_is_new() {
    // the bundled list covers the source's sets, so no set is new; the names a bundled install overwrote come back
    let dir = tempfile::tempdir().expect("dir");
    let portraits = DirPortraits::open(dir.path()).expect("folder");
    let source = FakeSource::new(&["OP01-001"]);
    let shipped = bundled(&["OP01-001"]);
    let updater = Updater {
        source: &source,
        portraits: &portraits,
        bundled: &shipped,
    };
    let mut store = FakeStore::default();
    let mut state = CheckState {
        checked: Some(0),
        resync: true,
        ..CheckState::default()
    };
    let outcome = updater.run_if_due(&mut store, &mut state, NOW).await;
    assert!(matches!(outcome, CheckOutcome::Updated(_)), "{outcome:?}");
    assert!(store.leaders.contains_key("OP01-001"), "the leader was synced");
    assert!(!state.resync, "the sync clears the pending resync");
}

#[tokio::test]
async fn without_a_pending_resync_a_current_list_is_not_synced_again() {
    let dir = tempfile::tempdir().expect("dir");
    let portraits = DirPortraits::open(dir.path()).expect("folder");
    let source = FakeSource::new(&["OP01-001"]);
    let shipped = bundled(&["OP01-001"]);
    let updater = Updater {
        source: &source,
        portraits: &portraits,
        bundled: &shipped,
    };
    let mut store = FakeStore::default();
    let mut state = CheckState {
        checked: Some(0),
        ..CheckState::default()
    };
    let outcome = updater.run_if_due(&mut store, &mut state, NOW).await;
    assert!(matches!(outcome, CheckOutcome::Current { .. }), "{outcome:?}");
    assert!(store.leaders.is_empty(), "nothing was fetched");
}

#[tokio::test]
async fn a_resync_that_left_a_portrait_out_syncs_again_at_the_next_check() {
    let dir = tempfile::tempdir().expect("dir");
    let portraits = DirPortraits::open(dir.path()).expect("folder");
    let mut source = FakeSource::new(&["OP01-001", "OP01-002"]);
    source.broken_images = vec!["OP01-002".into()];
    let shipped = bundled(&[]);
    let updater = Updater {
        source: &source,
        portraits: &portraits,
        bundled: &shipped,
    };
    let (mut store, mut state) = (
        FakeStore::default(),
        CheckState {
            checked: Some(0),
            resync: true,
            ..CheckState::default()
        },
    );
    let first = updater.run_if_due(&mut store, &mut state, NOW).await;
    assert!(
        matches!(first, CheckOutcome::Updated(ref r) if r.failed_portraits == 1),
        "{first:?}"
    );
    assert!(
        state.resync,
        "a portrait that didn't download keeps the resync for the next check"
    );
    let next = updater
        .run_if_due(&mut store, &mut state, NOW + CHECK_INTERVAL_SECS)
        .await;
    assert!(
        matches!(next, CheckOutcome::Updated(_)),
        "no new set, but the missing portrait is asked for again: {next:?}"
    );
}

#[tokio::test]
async fn a_release_day_corrected_in_the_store_is_a_written_store() {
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
    store.leaders.insert("OP02-001".into(), record("OP02-001"));
    store.releases.insert("OP01".into(), "2020-01-01".into());
    let outcome = updater.run_if_due(&mut store, &mut CheckState::default(), NOW).await;
    assert_eq!(
        outcome,
        CheckOutcome::Current { written: true },
        "OP01's day changed in the store, so the store must be kept"
    );
}

/// The daily check on an install that has every set the card lists know.
async fn check_with_own_list(source: &FakeSource, store: &mut FakeStore, state: &mut CheckState) -> CheckOutcome {
    let dir = tempfile::tempdir().expect("dir");
    let portraits = DirPortraits::open(dir.path()).expect("folder");
    let shipped = bundled(&[]);
    let updater = Updater {
        source,
        portraits: &portraits,
        bundled: &shipped,
    };
    updater.run_if_due(store, state, NOW).await
}

#[tokio::test]
async fn a_leader_added_to_timtappers_own_list_arrives_though_no_set_is_new() {
    let mut source = FakeSource::new(&[]);
    source.official = Some(vec![record("ST37-001")]);
    let (mut store, mut state) = (FakeStore::default(), CheckState::default());
    let outcome = check_with_own_list(&source, &mut store, &mut state).await;
    assert!(
        matches!(outcome, CheckOutcome::Updated(ref r) if r.added == 1),
        "{outcome:?}"
    );
    assert!(store.leaders.contains_key("ST37-001") && !state.resync);
    assert_eq!(state.checked, Some(NOW));
    state.checked = None;
    let again = check_with_own_list(&source, &mut store, &mut state).await;
    assert!(matches!(again, CheckOutcome::Current { .. }), "{again:?}");
    assert_eq!(source.official_asked.borrow().len(), 1, "nothing is asked for twice");
}

#[tokio::test]
async fn an_own_leader_whose_portrait_failed_makes_the_next_check_a_full_sync() {
    let mut source = FakeSource::new(&[]);
    source.official = Some(vec![record("ST37-001")]);
    source.broken_images = vec!["ST37-001".into()];
    let (mut store, mut state) = (FakeStore::default(), CheckState::default());
    check_with_own_list(&source, &mut store, &mut state).await;
    assert!(state.resync && store.leaders.contains_key("ST37-001"));
}

#[tokio::test]
async fn a_store_that_refuses_the_own_list_leaves_the_check_current() {
    let mut source = FakeSource::new(&[]);
    source.official = Some(vec![record("ST37-001")]);
    let mut store = FakeStore {
        refuse: true,
        ..FakeStore::default()
    };
    let outcome = check_with_own_list(&source, &mut store, &mut CheckState::default()).await;
    assert_eq!(outcome, CheckOutcome::Current { written: false });
}
