/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:33.071367
+ Revised: 	2026/12/15 21:09:47.557115
*/

//! The leader catalogue in the app: the bundled list is installed into the database when it is newer than the one
//! last installed (or the database has no leaders), so an app update brings its new leaders without a download and
//! an online correction survives later starts. A build that finds no stamp saved (the first start after an upgrade
//! from 2.3.1 or 1.5.0) installs the bundled list once; 2.3.1 installed it at every start, so no online list is lost
//! by that. Once a day a background check looks for a new set and updates the
//! catalogue when there is one; and Settings' "Update leaders" runs the full update on demand. All of them work on
//! the app's one shared database.

use std::rc::Rc;

mod endpoints;
mod state;

use timtapper_catalog::{Bundled, CatalogError, LeaderStore, install_bundled};
use timtapper_catalog_fetch::{CheckOutcome, CheckState, SyncError, Updater};
use timtapper_prefs::BUNDLED_LEADERS;
use timtapper_storage::SharedStore;
use timtapper_ui_shared::{LeaderUpdateError, LeaderUpdates, LeadersUpdated, LocalFuture, SettingsStore};

/// The catalogue shipped with this build.
const BUNDLED: &str = include_str!("../../../../assets/data/leaders.json");

/// The bundled catalogue.
///
/// # Errors
/// The shipped file doesn't parse (a broken build; a test guards it).
pub fn bundled() -> Result<Bundled, String> {
    Bundled::parse(BUNDLED).map_err(|e| format!("the bundled leader list is broken: {e}"))
}

/// Whether the bundled list must be installed: no stamp is saved yet (a first start, or the first start after an
/// upgrade from 2.3.1 or 1.5.0), it is newer than the one saved, or the store holds no leaders at all (the browser can
/// lose the database and the settings separately).
#[must_use]
pub fn install_due(stamp: &str, saved: Option<&str>, leaders: usize) -> bool {
    leaders == 0
        || match saved {
            None => true,
            Some(saved) => stamp > saved,
        }
}

/// Installs the bundled list into `store` when [`install_due`] says so, keeps the store, then remembers the list's
/// stamp. An installed list is never re-installed while it is current, so corrections made online stay.
///
/// # Errors
/// The bundled list is broken, the database refused the write, or the browser refused to keep the bytes.
pub async fn install_if_due(store: &mut SharedStore, settings: &dyn SettingsStore) -> Result<(), String> {
    let bundled = bundled()?;
    let stamp = bundled.generated.clone().unwrap_or_default();
    let saved = settings.get(BUNDLED_LEADERS);
    let leaders = store
        .leaders()
        .map_err(|e| format!("could not read the leaders: {e}"))?
        .len();
    if !install_due(&stamp, saved.as_deref(), leaders) {
        return Ok(());
    }
    let upserted = install_bundled(store, &bundled).map_err(|e| format!("could not install the leaders: {e}"))?;
    tracing::info!(
        added = upserted.added,
        updated = upserted.updated,
        stamp = %stamp,
        "bundled leaders installed"
    );
    store
        .keep()
        .await
        .map_err(|e| format!("could not keep the leaders: {e}"))?;
    if let Err(why) = settings.set(BUNDLED_LEADERS, &stamp) {
        // the next start installs the same list again: harmless, and the store is already kept
        tracing::warn!(why, "bundled leaders stamp not remembered");
    }
    Ok(())
}

/// What a background check ended with: its outcome, or an update made in memory that the browser refused to keep (the
/// screens show it, and the next start checks again).
#[derive(Debug)]
enum Finished {
    Checked(CheckOutcome),
    NotKept { why: String },
}

/// Joins a check's outcome with whether the store it changed was kept: an update that was not kept is [`Finished::NotKept`],
/// not an update.
fn finish(outcome: CheckOutcome, kept: Result<(), String>) -> Finished {
    match (outcome, kept) {
        (CheckOutcome::Updated(_), Err(why)) => Finished::NotKept { why },
        (outcome, _) => Finished::Checked(outcome),
    }
}

/// The daily check, run in the background after start; whether it changed the catalogue in memory. Never fails: what
/// happened is logged, and a failure leaves the remembered state so the next start tries again.
pub async fn check_in_background(mut store: SharedStore, settings: Rc<dyn SettingsStore>) -> bool {
    let finished = match check(&mut store, settings.as_ref()).await {
        Ok(finished) => finished,
        Err(e) => {
            tracing::warn!(error = %e, "background leader check skipped");
            return false;
        }
    };
    match &finished {
        Finished::NotKept { why } => tracing::error!(
            why,
            "leader catalogue updated but not kept: the next start checks again"
        ),
        Finished::Checked(CheckOutcome::Failed(why)) => tracing::warn!("{why}"),
        Finished::Checked(CheckOutcome::Updated(result)) => tracing::info!(
            added = result.added,
            updated = result.updated,
            failed_portraits = result.failed_portraits,
            "leader catalogue updated"
        ),
        Finished::Checked(other) => tracing::debug!(outcome = ?other, "leader check"),
    }
    matches!(
        finished,
        Finished::NotKept { .. }
            | Finished::Checked(CheckOutcome::Updated(_) | CheckOutcome::Current { new_release_days: true })
    )
}

async fn check(store: &mut SharedStore, settings: &dyn SettingsStore) -> Result<Finished, String> {
    let bundled = bundled()?;
    let mut state = state::recall(settings);
    let source = endpoints::source()?;
    let portraits = crate::portraits::folder()?;
    let updater = Updater {
        source: &source,
        portraits: &portraits,
        bundled: &bundled,
    };
    let outcome = updater.run_if_due(store, &mut state, timtapper_clock::now_unix()).await;
    let kept = if matches!(outcome, CheckOutcome::Updated(_)) {
        keep_store(store).await
    } else {
        Ok(())
    };
    let remembered = match outcome {
        CheckOutcome::Current { .. } | CheckOutcome::Updated(_) => remember_if_kept(&kept, settings, &state),
        CheckOutcome::NotDue | CheckOutcome::Failed(_) => Ok(()),
    };
    if let Err(why) = remembered {
        tracing::warn!(why, "leader check state not remembered");
    }
    Ok(finish(outcome, kept))
}

/// Keeps the store after a catalogue update, so the next start has it. A failure is logged and returned.
async fn keep_store(store: &SharedStore) -> Result<(), String> {
    store.keep().await.map_err(|e| {
        tracing::error!(error = %e, "leaders not kept");
        format!("could not keep the leaders: {e}")
    })
}

/// Remembers the check's state, but only once the catalogue it describes was kept: otherwise the next start checks
/// again, rather than trusting a set list the browser never saved.
fn remember_if_kept(kept: &Result<(), String>, settings: &dyn SettingsStore, state: &CheckState) -> Result<(), String> {
    kept.clone()?;
    state::remember(settings, state)
}

/// Settings' "Update leaders": the whole catalogue downloaded now.
pub struct AppLeaderUpdates {
    /// Where the set list of this update is remembered, so the daily check knows it.
    pub settings: Rc<dyn SettingsStore>,
}

impl LeaderUpdates for AppLeaderUpdates {
    fn run(&self, store: SharedStore) -> LocalFuture<Result<LeadersUpdated, LeaderUpdateError>> {
        let settings = Rc::clone(&self.settings);
        Box::pin(async move { update_now(store, settings.as_ref()).await })
    }
}

async fn update_now(mut store: SharedStore, settings: &dyn SettingsStore) -> Result<LeadersUpdated, LeaderUpdateError> {
    let bundled = bundled().map_err(LeaderUpdateError::Other)?;
    let source = endpoints::source().map_err(LeaderUpdateError::Other)?;
    let portraits = crate::portraits::folder().map_err(LeaderUpdateError::Other)?;
    let updater = Updater {
        source: &source,
        portraits: &portraits,
        bundled: &bundled,
    };
    let result = updater.sync(&mut store).await.map_err(|e| match e {
        SyncError::Catalog(CatalogError::Network(why)) => LeaderUpdateError::Network(why),
        other => LeaderUpdateError::Other(other.to_string()),
    })?;
    let kept = keep_store(&store).await;
    if let Some(sources) = &result.sources {
        let state = CheckState {
            checked: Some(timtapper_clock::now_unix()),
            sources: sources.clone(),
            portrait_retries: 0,
        };
        if let Err(why) = remember_if_kept(&kept, settings, &state) {
            tracing::warn!(why, "leader check state not remembered");
        }
    }
    kept.map_err(LeaderUpdateError::Other)?;
    Ok(LeadersUpdated {
        added: result.added,
        updated: result.updated,
        failed_portraits: result.failed_portraits,
    })
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use std::cell::RefCell;
    use std::collections::HashMap;

    use futures_util::FutureExt;
    use timtapper_catalog::{LeaderRecord, LeaderStore};
    use timtapper_storage::{SharedStore, SqliteStore};
    use timtapper_ui_shared::SettingsStore;

    use timtapper_catalog_fetch::{CheckOutcome, CheckState, SyncResult};

    use super::{Finished, bundled, finish, install_due, install_if_due, remember_if_kept};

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
        let refused = Err("the browser refused".to_owned());
        assert!(
            matches!(finish(updated(), refused), Finished::NotKept { why } if why == "the browser refused"),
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
            finish(CheckOutcome::NotDue, Err("unused".into())),
            Finished::Checked(CheckOutcome::NotDue)
        ));
    }

    /// Settings kept in memory.
    #[derive(Default)]
    struct Memory(RefCell<HashMap<String, String>>);

    impl SettingsStore for Memory {
        fn get(&self, key: &str) -> Option<String> {
            self.0.borrow().get(key).cloned()
        }

        fn set(&self, key: &str, value: &str) -> Result<(), String> {
            self.0.borrow_mut().insert(key.into(), value.into());
            Ok(())
        }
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
        };
        let refused = Err("the browser refused".to_owned());
        assert!(
            remember_if_kept(&refused, &settings, &state).is_err(),
            "a refused keep is reported"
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
}
