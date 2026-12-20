/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/16 09:00:00.000000
+ Revised: 	2026/12/20 03:06:45.767428
*/

//! The app's leader catalogue: the daily check's outcomes and state, a manual update's state and errors, and the
//! install's rules that the table in `install_tests.rs` doesn't cover.

use futures_util::FutureExt;
use timtapper_catalog::LeaderRecord;
use timtapper_catalog::LeaderStore;
use timtapper_catalog_fetch::{CheckOutcome, CheckState, SyncError, SyncResult};
use timtapper_events::StoreError;
use timtapper_storage::{SharedStore, SqliteStore};
use timtapper_ui_shared::SettingsStore;

use super::fixtures::{Memory, Refusing, run};
use super::install::{install_due, install_if_due};
use super::{Finished, after_update, background, bundled, changed, finish, remember_if_kept, sync_error};

use timtapper_ui_shared::LeaderUpdateError;

fn updated() -> CheckOutcome {
    CheckOutcome::Updated(SyncResult {
        added: 2,
        updated: 1,
        failed_portraits: 0,
        sources: None,
    })
}

#[test]
fn an_update_the_browser_refused_to_keep_is_not_reported_as_an_update() {
    let refused = Err(StoreError::Database("the browser refused".into()));
    assert!(
        matches!(finish(updated(), refused), Finished::NotKept { why: StoreError::Database(ref why) } if why == "the browser refused"),
        "a refused keep is not an update"
    );
}

#[test]
fn a_kept_update_or_a_check_without_one_is_reported_as_it_was() {
    assert!(matches!(
        finish(updated(), Ok(())),
        Finished::Checked(CheckOutcome::Updated(_))
    ));
    assert!(matches!(
        finish(CheckOutcome::NotDue, Err(StoreError::Stale)),
        Finished::Checked(CheckOutcome::NotDue)
    ));
}

#[test]
fn the_bundled_list_parses() {
    assert!(bundled().expect("parses").leaders.len() > 100);
}

#[test]
fn the_bundled_list_is_installed_first_then_only_when_newer() {
    assert!(install_due("2026-12-01", None, 5), "never installed");
    assert!(install_due("2026-12-01", Some("2026-11-30"), 5), "a newer list");
    assert!(!install_due("2026-12-01", Some("2026-12-01"), 5), "the same list");
    assert!(
        !install_due("2026-12-01", Some("2026-12-09"), 5),
        "an older list is not installed"
    );
    assert!(
        install_due("2026-12-01", Some("2026-12-09"), 0),
        "an empty store gets the list anyway"
    );
}

#[test]
fn check_state_is_remembered_only_once_the_catalogue_is_kept() {
    let settings = Memory::default();
    let state = CheckState {
        checked: Some(1_800_000_000),
        sources: ["OP-01".to_owned()].into(),
        portrait_retries: 0,
        resync: false,
    };
    let refused = Err(StoreError::Database("the browser refused".into()));
    assert!(
        remember_if_kept(&refused, &settings, &state).is_ok(),
        "a refused keep is not a failure to remember: its caller tells and logs it"
    );
    assert_eq!(
        settings.get(timtapper_prefs::LEADERS_CHECKED),
        None,
        "nothing remembered"
    );
    remember_if_kept(&Ok(()), &settings, &state).expect("remembered once kept");
    assert_eq!(
        settings.get(timtapper_prefs::LEADERS_CHECKED).as_deref(),
        Some("1800000000")
    );
}

#[test]
fn the_first_install_after_an_upgrade_makes_the_online_check_due_at_once() {
    let mut store = SharedStore::new(SqliteStore::create_in_memory().expect("a fresh database"));
    let settings = Memory::default();
    settings
        .set(timtapper_prefs::LEADERS_CHECKED, "1800000000")
        .expect("remembered");
    install_if_due(&mut store, &settings)
        .now_or_never()
        .expect("ready")
        .expect("installed");
    assert_eq!(
        super::state::recall(&settings).checked,
        Some(0),
        "a check time of 0 is long past, so the check runs now"
    );
    assert!(
        timtapper_catalog::is_due(Some(0), 1_800_000_000),
        "is_due reads 0 as due"
    );
}

#[test]
fn a_later_start_does_not_make_the_check_due_again() {
    let mut store = SharedStore::new(SqliteStore::create_in_memory().expect("a fresh database"));
    let settings = Memory::default();
    install_if_due(&mut store, &settings)
        .now_or_never()
        .expect("ready")
        .expect("installed");
    settings
        .set(timtapper_prefs::LEADERS_CHECKED, "1800000000")
        .expect("remembered");
    install_if_due(&mut store, &settings)
        .now_or_never()
        .expect("ready")
        .expect("checked");
    assert_eq!(
        settings.get(timtapper_prefs::LEADERS_CHECKED).as_deref(),
        Some("1800000000"),
        "the stamp is current, so nothing was installed and the check time stays"
    );
}

#[test]
fn a_first_start_installs_and_remembers_the_stamp() {
    let mut store = SharedStore::new(SqliteStore::create_in_memory().expect("a fresh database"));
    let settings = Memory::default();
    install_if_due(&mut store, &settings)
        .now_or_never()
        .expect("ready")
        .expect("installed");
    let installed = store.leaders().expect("reads").len();
    assert!(installed > 100, "the bundled leaders are in the store");
    assert_eq!(
        settings.get(timtapper_prefs::BUNDLED_LEADERS),
        bundled().expect("parses").generated
    );
}

#[test]
fn a_later_start_keeps_an_online_correction_to_an_installed_leader() {
    let mut store = SharedStore::new(SqliteStore::create_in_memory().expect("a fresh database"));
    let settings = Memory::default();
    install_if_due(&mut store, &settings)
        .now_or_never()
        .expect("ready")
        .expect("installed");
    let first = bundled().expect("parses").leaders.remove(0);
    let corrected = LeaderRecord {
        name: "Corrected online".into(),
        ..first.clone()
    };
    store
        .upsert_leaders(std::slice::from_ref(&corrected))
        .expect("corrected");
    install_if_due(&mut store, &settings)
        .now_or_never()
        .expect("ready")
        .expect("checked");
    let kept = store
        .leaders()
        .expect("reads")
        .into_iter()
        .find(|l| l.code == first.code);
    assert_eq!(kept.map(|l| l.name).as_deref(), Some("Corrected online"));
}

#[test]
fn an_install_over_the_database_asks_for_a_full_sync_once() {
    let mut store = SharedStore::new(SqliteStore::create_in_memory().expect("a fresh database"));
    let settings = Memory::default();
    install_if_due(&mut store, &settings)
        .now_or_never()
        .expect("ready")
        .expect("installed");
    let pending = super::state::recall(&settings);
    assert!(
        pending.resync,
        "the online names the install overwrote are fetched again"
    );
    assert_eq!(pending.checked, Some(0), "and the check is due now");
    // the check that runs clears it (remembered as a kept check does), so a later start does not sync again
    super::state::remember(
        &settings,
        &CheckState {
            resync: false,
            ..pending
        },
    )
    .expect("remembered");
    install_if_due(&mut store, &settings)
        .now_or_never()
        .expect("ready")
        .expect("checked");
    assert!(
        !super::state::recall(&settings).resync,
        "a start that installs nothing does not ask again"
    );
}

#[test]
fn a_refused_resync_mark_leaves_the_check_as_it_was() {
    let mut store = SharedStore::new(SqliteStore::create_in_memory().expect("a fresh database"));
    let refusing = Refusing {
        inner: Memory::default(),
        key: Some(timtapper_prefs::LEADERS_RESYNC),
    };
    refusing
        .set(timtapper_prefs::LEADERS_CHECKED, "1800000000")
        .expect("remembered");
    run(install_if_due(&mut store, &refusing)).expect("the start goes on");
    assert_eq!(
        refusing.get(timtapper_prefs::LEADERS_CHECKED).as_deref(),
        Some("1800000000"),
        "the check is not made due without its pending full sync"
    );
    assert_eq!(
        refusing.get(timtapper_prefs::BUNDLED_LEADERS),
        bundled().expect("parses").generated,
        "the list is installed (the catalogue was empty) and kept, so its stamp is remembered"
    );
}

#[test]
fn a_refused_keep_of_written_release_days_is_not_kept_and_shows_the_stale_banner() {
    let refused = finish(CheckOutcome::Current { written: true }, Err(StoreError::Stale));
    let background = background(refused);
    assert!(background.changed, "the change shows in memory");
    assert!(
        matches!(background.not_kept, Some(StoreError::Stale)),
        "the refusal reaches the shell, which shows the stale banner"
    );
}

#[test]
fn only_an_update_or_written_release_days_change_the_store() {
    assert!(changed(&updated()));
    assert!(changed(&CheckOutcome::Current { written: true }));
    assert!(!changed(&CheckOutcome::Current { written: false }));
    assert!(!changed(&CheckOutcome::NotDue));
}

fn synced(failed_portraits: usize) -> SyncResult {
    SyncResult {
        added: 0,
        updated: 0,
        failed_portraits,
        sources: None,
    }
}

#[test]
fn an_update_with_a_portrait_missing_keeps_the_resync_for_the_next_check() {
    let pending = CheckState {
        resync: true,
        ..CheckState::default()
    };
    let after = after_update(pending, &synced(1), 1_800_000_000);
    assert!(
        after.resync,
        "a portrait that didn't download is asked for again at the next check"
    );
    assert_eq!(after.portrait_retries, 1);
}

#[test]
fn an_update_with_every_portrait_clears_the_resync() {
    let pending = CheckState {
        resync: true,
        ..CheckState::default()
    };
    let after = after_update(pending, &synced(0), 1_800_000_000);
    assert!(!after.resync, "every leader came with its picture");
    assert_eq!(after.checked, Some(1_800_000_000));
}

#[test]
fn a_refused_write_during_a_leader_update_is_a_store_error_not_a_generic_one() {
    assert_eq!(
        sync_error(SyncError::Store(StoreError::Stale)),
        LeaderUpdateError::Store(StoreError::Stale)
    );
}
