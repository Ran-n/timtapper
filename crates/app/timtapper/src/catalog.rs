/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:33.071367
+ Revised: 	2026/12/20 17:15:12.705758
*/

//! The leader catalogue in the app: the bundled list is installed into the database when it is newer than the one
//! last installed (or the database has no leaders), so an app update brings its new leaders without a download and
//! an online correction survives later starts. Every install of the bundled list marks the daily check due with a full
//! sync pending (`leaders_resync`), so the online names it overwrote are fetched again at once, whatever sets are new.
//! Once a day a background check looks for a new set and updates the catalogue when there is one; and Settings'
//! "Update leaders" runs the full update on demand. All of them work on the app's one shared database.
//!
//! Each failure is logged once: a refused save by the code that tells the person about it (`tell_not_kept`), any
//! other by the layer that met it. The callers tell the person and refresh the screens without saving again.

use std::rc::Rc;

mod endpoints;
mod install;
mod state;

use timtapper_catalog::{Bundled, CatalogError, stand_in};
use timtapper_catalog_fetch::{CheckOutcome, CheckState, SyncError, SyncResult, Updater};
use timtapper_events::StoreError;
use timtapper_storage::SharedStore;
use timtapper_ui_shared::{LeaderUpdateError, LeaderUpdates, LeadersUpdated, LocalFuture, SettingsStore};

pub use install::{Unsaved, install_if_due};

/// The catalogue shipped with this build.
const BUNDLED: &str = include_str!("../../../../assets/data/leaders.json");

/// The bundled catalogue, with the stand-in leader (its picture is bundled like the others').
///
/// # Errors
/// The shipped file doesn't parse (a broken build; a test guards it).
pub fn bundled() -> Result<Bundled, String> {
    let mut bundled = Bundled::parse(BUNDLED).map_err(|e| format!("the bundled leader list is broken: {e}"))?;
    bundled.leaders.push(stand_in());
    Ok(bundled)
}

/// What a background check ended with: its outcome, or a change made in memory that the browser refused to keep (the
/// screens show it, and the next start checks again).
#[derive(Debug)]
enum Finished {
    Checked(CheckOutcome),
    NotKept { why: StoreError },
}

/// What a background check left for the shell: whether the catalogue changed in memory (the readers redraw), and the
/// store's refusal when that change could not be kept (a stale tab: the shell's banner must show it).
#[derive(Debug, Default)]
pub struct Background {
    /// The catalogue changed in memory.
    pub changed: bool,
    /// Why the change could not be kept.
    pub not_kept: Option<StoreError>,
}

/// Whether a check changed the store, which then has to be kept: an update, or release days written.
fn changed(outcome: &CheckOutcome) -> bool {
    matches!(
        outcome,
        CheckOutcome::Updated(_) | CheckOutcome::Current { written: true }
    )
}

/// Joins a check's outcome with whether the store it changed was kept: a change that was not kept is
/// [`Finished::NotKept`], not an update.
fn finish(outcome: CheckOutcome, kept: Result<(), StoreError>) -> Finished {
    match kept {
        Err(why) if changed(&outcome) => Finished::NotKept { why },
        _ => Finished::Checked(outcome),
    }
}

/// Logs what the background check ended with (a refused keep is logged by the shell when it tells the person) and says
/// what the shell must do about it.
fn background(finished: Finished) -> Background {
    match finished {
        Finished::NotKept { why } => Background {
            changed: true,
            not_kept: Some(why),
        },
        Finished::Checked(outcome) => {
            log_outcome(&outcome);
            Background {
                changed: changed(&outcome),
                not_kept: None,
            }
        }
    }
}

fn log_outcome(outcome: &CheckOutcome) {
    match outcome {
        CheckOutcome::Failed(why) => tracing::warn!("{why}"),
        CheckOutcome::Updated(result) => tracing::info!(
            added = result.added,
            updated = result.updated,
            failed_portraits = result.failed_portraits,
            "leader catalogue updated"
        ),
        other => tracing::debug!(outcome = ?other, "leader check"),
    }
}

/// The daily check, run in the background after start. Never fails: what happened is logged, and a failure leaves the
/// remembered state so the next start tries again.
pub async fn check_in_background(mut store: SharedStore, settings: Rc<dyn SettingsStore>) -> Background {
    match check(&mut store, settings.as_ref()).await {
        Ok(finished) => background(finished),
        Err(e) => {
            tracing::warn!(error = %e, "background leader check skipped");
            Background::default()
        }
    }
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
    let kept = if changed(&outcome) {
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

/// Keeps the store after a catalogue change, so the next start has it. A failure is returned as it was, for the caller
/// to tell the person (`tell_not_kept` logs it once).
async fn keep_store(store: &SharedStore) -> Result<(), StoreError> {
    store.keep().await
}

/// Remembers the check's state, but only once the catalogue it describes was kept: otherwise the next start checks
/// again, rather than trusting a set list the browser never saved. A refused keep is not a failure to remember: it is
/// not logged here, its caller tells the person and logs it (`tell_not_kept`).
fn remember_if_kept(
    kept: &Result<(), StoreError>,
    settings: &dyn SettingsStore,
    state: &CheckState,
) -> Result<(), String> {
    match kept {
        Ok(()) => state::remember(settings, state),
        Err(_) => Ok(()),
    }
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
    let result = updater.sync(&mut store).await.map_err(sync_error)?;
    let kept = keep_store(&store).await;
    let state = after_update(state::recall(settings), &result, timtapper_clock::now_unix());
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

/// What an update the person asked for does to the check's state: the same as the daily check's after a sync, so a
/// portrait that didn't download is asked for again at the next check, and the full sync stays pending until every
/// portrait came or [`timtapper_catalog_fetch::PORTRAIT_RETRIES`] daily checks have retried.
fn after_update(mut state: CheckState, result: &SyncResult, now: i64) -> CheckState {
    state.synced(result, now);
    state
}

/// Why a sync failed, for the leader update: a refused write is [`LeaderUpdateError::Store`] (told, and logged, by the
/// caller), a download that failed is the network's, anything else is for the log only.
fn sync_error(error: SyncError<StoreError>) -> LeaderUpdateError {
    match error {
        SyncError::Catalog(CatalogError::Network(why)) => LeaderUpdateError::Network(why),
        SyncError::Catalog(other) => LeaderUpdateError::Other(other.to_string()),
        SyncError::Store(error) => LeaderUpdateError::Store(error),
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod fixtures;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod install_tests;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;
