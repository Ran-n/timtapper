/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:33.071367
+ Revised: 	2026/12/15 12:49:58.028499
*/

//! The leader catalogue in the app: the bundled list is installed into the database on every start (an app update
//! brings its new leaders without a download); once a day a background check looks for a new set and updates the
//! catalogue when there is one; and Settings' "Update leaders" runs the full update on demand. All of them work on
//! the app's one shared database.

use std::rc::Rc;

mod endpoints;
mod state;

use timtapper_catalog::{Bundled, CatalogError, install_bundled};
use timtapper_catalog_fetch::{CheckOutcome, CheckState, SyncError, Updater};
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

/// Brings `store`'s catalogue up to the bundled list; whether that changed anything.
///
/// # Errors
/// The bundled list is broken or the database refused the write.
pub fn install(store: &mut SharedStore) -> Result<bool, String> {
    let bundled = bundled()?;
    let upserted = install_bundled(store, &bundled).map_err(|e| format!("could not install the leaders: {e}"))?;
    let changed = upserted.added + upserted.updated > 0;
    if changed {
        tracing::info!(
            added = upserted.added,
            updated = upserted.updated,
            "bundled leaders installed"
        );
    }
    Ok(changed)
}

/// The daily check, run in the background after start; whether it changed the catalogue. Never fails: what
/// happened is logged, and a failure leaves the remembered state so the next start tries again.
pub async fn check_in_background(mut store: SharedStore, settings: Rc<dyn SettingsStore>) -> bool {
    let outcome = match check(&mut store, settings.as_ref()).await {
        Ok(outcome) => outcome,
        Err(e) => {
            tracing::warn!(error = %e, "background leader check skipped");
            return false;
        }
    };
    match &outcome {
        CheckOutcome::Failed(why) => tracing::warn!("{why}"),
        CheckOutcome::Updated(result) => tracing::info!(
            added = result.added,
            updated = result.updated,
            failed_portraits = result.failed_portraits,
            "leader catalogue updated"
        ),
        other => tracing::debug!(outcome = ?other, "leader check"),
    }
    matches!(
        outcome,
        CheckOutcome::Updated(_) | CheckOutcome::Current { new_release_days: true }
    )
}

async fn check(store: &mut SharedStore, settings: &dyn SettingsStore) -> Result<CheckOutcome, String> {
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
    if matches!(outcome, CheckOutcome::Current { .. } | CheckOutcome::Updated(_)) {
        state::remember(settings, &state)?;
    }
    Ok(outcome)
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
    if let Some(sources) = &result.sources {
        let state = CheckState {
            checked: Some(timtapper_clock::now_unix()),
            sources: sources.clone(),
            portrait_retries: 0,
        };
        if let Err(e) = state::remember(settings, &state) {
            tracing::warn!(error = %e, "leader check state not remembered");
        }
    }
    Ok(LeadersUpdated {
        added: result.added,
        updated: result.updated,
        failed_portraits: result.failed_portraits,
    })
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    #[test]
    fn the_bundled_list_parses() {
        assert!(super::bundled().expect("parses").leaders.len() > 100);
    }
}
