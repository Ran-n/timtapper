/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:33.071367
+ Revised: 	2026/12/20 00:40:26.933267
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

use timtapper_catalog::{Bundled, CatalogError, LeaderStore, Upserted, install_bundled};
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

/// Installs the bundled list into `store` when [`install_due`] says so, keeps the store, then the list's stamp is
/// remembered (before the install, see `mark_install`). An installed list is never re-installed while it is
/// current, so corrections made online stay.
///
/// # Errors
/// The bundled list is broken (as an incompatible database), or the database refused the read, the write or the keep
/// (typed, so the start screen can tell the person in their language). A setting that can't be written is logged, not
/// returned: the start goes on without the install, and the next start that can remember it tries again (an empty
/// catalogue is installed anyway).
pub async fn install_if_due(store: &mut SharedStore, settings: &dyn SettingsStore) -> Result<(), StoreError> {
    let bundled = bundled().map_err(StoreError::Incompatible)?;
    let stamp = bundled.generated.clone().unwrap_or_default();
    let saved = settings.get(BUNDLED_LEADERS);
    let leaders = store.leaders()?.len();
    if !install_due(&stamp, saved.as_deref(), leaders) {
        return Ok(());
    }
    if let Err(why) = mark_install(settings, &stamp, saved.as_deref()) {
        // an empty catalogue is worse than a list installed without its marks, so only a catalogue with leaders waits
        tracing::error!(why, leaders, "bundled leaders not marked as installed");
        if leaders > 0 {
            return Ok(());
        }
    }
    let upserted = match install_and_keep(store, &bundled).await {
        Ok(upserted) => upserted,
        Err(e) => {
            restore_stamp(settings, saved.as_deref());
            return Err(e);
        }
    };
    tracing::info!(
        added = upserted.added,
        updated = upserted.updated,
        stamp = %stamp,
        "bundled leaders installed"
    );
    Ok(())
}

/// Installs the bundled list into `store` and keeps it.
async fn install_and_keep(store: &mut SharedStore, bundled: &Bundled) -> Result<Upserted, StoreError> {
    let upserted = install_bundled(store, bundled)?;
    store.keep().await?;
    Ok(upserted)
}

/// Remembers the install before it runs: the stamp, then that the leader check is due and must sync every leader (its
/// last check time becomes 0, which [`timtapper_catalog::is_due`] reads as long past, and the full sync is pending).
/// The bundled list just replaced whatever the online check had fetched, so the check then runs at once rather than at
/// its next day. A write that fails puts the stamp back (the next start then installs again), so a failed mark is an
/// install that doesn't happen this start.
fn mark_install(settings: &dyn SettingsStore, stamp: &str, previous: Option<&str>) -> Result<(), String> {
    let marked = settings
        .set(BUNDLED_LEADERS, stamp)
        .and_then(|()| settings.set(LEADERS_RESYNC, "1"))
        .and_then(|()| settings.set(LEADERS_CHECKED, "0"));
    marked.inspect_err(|_| restore_stamp(settings, previous))
}

/// Puts the stamp `previous` back (an empty one when there was none, which any list is newer than). A failure is
/// logged: the next start may then skip an install that never happened.
fn restore_stamp(settings: &dyn SettingsStore, previous: Option<&str>) {
    if let Err(why) = settings.set(BUNDLED_LEADERS, previous.unwrap_or_default()) {
        tracing::error!(why, "bundled leaders stamp not restored");
    }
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

/// Logs what the background check ended with and says what the shell must do about it.
fn background(finished: Finished) -> Background {
    match finished {
        Finished::NotKept { why } => {
            tracing::error!(why = %why, "leader catalogue changed but not kept: the next start checks again");
            Background {
                changed: true,
                not_kept: Some(why),
            }
        }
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
