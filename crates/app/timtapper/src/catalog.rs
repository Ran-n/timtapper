/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:33.071367
+ Revised: 	2026/12/19 23:22:40.137669
*/

//! The leader catalogue in the app: the bundled list is installed into the database when it is newer than the one
//! last installed (or the database has no leaders), so an app update brings its new leaders without a download and
//! an online correction survives later starts. Every install of the bundled list marks the daily check due with a full
//! sync pending (`leaders_resync`), so the online names it overwrote are fetched again at once, whatever sets are new.
//! Once a day a background check looks for a new set and updates the catalogue when there is one; and Settings'
//! "Update leaders" runs the full update on demand. All of them work on the app's one shared database.

use std::rc::Rc;

mod endpoints;
mod state;

use timtapper_catalog::{Bundled, CatalogError, LeaderStore, install_bundled};
use timtapper_catalog_fetch::{CheckOutcome, CheckState, SyncError, Updater};
use timtapper_events::StoreError;
use timtapper_prefs::{BUNDLED_LEADERS, LEADERS_CHECKED, LEADERS_RESYNC};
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
/// The bundled list is broken (as an incompatible database), or the database refused the read, the write or the keep
/// (typed, so the start screen can tell the person in their language).
pub async fn install_if_due(store: &mut SharedStore, settings: &dyn SettingsStore) -> Result<(), StoreError> {
    let bundled = bundled().map_err(StoreError::Incompatible)?;
    let stamp = bundled.generated.clone().unwrap_or_default();
    let saved = settings.get(BUNDLED_LEADERS);
    let leaders = store.leaders()?.len();
    if !install_due(&stamp, saved.as_deref(), leaders) {
        return Ok(());
    }
    let upserted = install_bundled(store, &bundled)?;
    tracing::info!(
        added = upserted.added,
        updated = upserted.updated,
        stamp = %stamp,
        "bundled leaders installed"
    );
    store.keep().await?;
    if let Err(why) = settings.set(BUNDLED_LEADERS, &stamp) {
        // the next start installs the same list again: harmless, and the store is already kept
        tracing::warn!(why, "bundled leaders stamp not remembered");
    }
    // the bundled list just replaced whatever the online check had fetched, so the check is due now (a time of 0 is
    // long past) and syncs every leader, whatever sets are new, rather than at its next day
    mark_check_due(settings);
    Ok(())
}

/// Remembers that the leader check is due and must sync every leader: its last check time becomes 0, which
/// [`timtapper_catalog::is_due`] reads as long past, and the full sync is pending. A failure is logged; the check then
/// runs at the next start that finds the state as it was (and this is marked again, since the list installs again).
fn mark_check_due(settings: &dyn SettingsStore) {
    if let Err(why) = settings.set(LEADERS_CHECKED, "0") {
        tracing::warn!(why, "leader check not marked due");
    }
    if let Err(why) = settings.set(LEADERS_RESYNC, "1") {
        tracing::warn!(why, "leader resync not marked");
    }
}

/// What a background check ended with: its outcome, or an update made in memory that the browser refused to keep (the
/// screens show it, and the next start checks again).
#[derive(Debug)]
enum Finished {
    Checked(CheckOutcome),
    NotKept { why: StoreError },
}

/// Joins a check's outcome with whether the store it changed was kept: an update that was not kept is [`Finished::NotKept`],
/// not an update.
fn finish(outcome: CheckOutcome, kept: Result<(), StoreError>) -> Finished {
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
            why = %why,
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

/// Keeps the store after a catalogue update, so the next start has it. A failure is logged and returned as it was, so
/// the person is told it in their language (`store_error_sentence`).
async fn keep_store(store: &SharedStore) -> Result<(), StoreError> {
    store
        .keep()
        .await
        .inspect_err(|e| tracing::error!(error = %e, "leaders not kept"))
}

/// Remembers the check's state, but only once the catalogue it describes was kept: otherwise the next start checks
/// again, rather than trusting a set list the browser never saved.
fn remember_if_kept(
    kept: &Result<(), StoreError>,
    settings: &dyn SettingsStore,
    state: &CheckState,
) -> Result<(), String> {
    kept.as_ref().map_err(ToString::to_string)?;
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
    // every leader was just synced, so no resync is pending; the sets and the check time follow when the list gave them
    let mut state = state::recall(settings);
    state.resync = false;
    if let Some(sources) = &result.sources {
        state.checked = Some(timtapper_clock::now_unix());
        state.sources.clone_from(sources);
        state.portrait_retries = 0;
    }
    if let Err(why) = remember_if_kept(&kept, settings, &state) {
        tracing::warn!(why, "leader check state not remembered");
    }
    kept.map_err(LeaderUpdateError::Store)?;
    Ok(LeadersUpdated {
        added: result.added,
        updated: result.updated,
        failed_portraits: result.failed_portraits,
    })
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;
