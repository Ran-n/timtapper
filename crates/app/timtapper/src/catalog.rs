/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:33.071367
+ Revised: 	2026/12/14 20:53:28.625871
*/

//! The leader catalogue in the app: the bundled list is installed into the database on every start (an app update
//! brings its new leaders without a download); once a day a background check looks for a new set and updates the
//! catalogue when there is one; and Settings' "Update leaders" runs the full update on demand. All of them work on
//! the app's one shared database.

use std::rc::Rc;

use timtapper_catalog::{Bundled, CatalogError, install_bundled};
use timtapper_catalog_fetch::{CheckOutcome, CheckState, Endpoints, HttpSource, SyncError, Updater};
use timtapper_prefs::{LEADER_PORTRAIT_RETRIES, LEADER_SOURCES, LEADERS_CHECKED};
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

/// The catalogue's web source. A driven build (feature `test-driver`) has none: the rendered tests never reach the
/// network, so its check and its "Update leaders" fail as offline ones do.
fn source() -> Result<HttpSource, String> {
    if cfg!(feature = "test-driver") {
        return Err("a driven build never goes online".into());
    }
    HttpSource::new(Endpoints::default()).map_err(|e| e.to_string())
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
    let mut state = recall(settings);
    let source = source()?;
    let portraits = crate::portraits::folder()?;
    let updater = Updater {
        source: &source,
        portraits: &portraits,
        bundled: &bundled,
    };
    let outcome = updater.run_if_due(store, &mut state, timtapper_clock::now_unix()).await;
    if matches!(outcome, CheckOutcome::Current { .. } | CheckOutcome::Updated(_)) {
        remember(settings, &state)?;
    }
    Ok(outcome)
}

/// The check's state as last remembered; a value that doesn't read is logged and treated as never checked.
fn recall(settings: &dyn SettingsStore) -> CheckState {
    let checked = settings.get(LEADERS_CHECKED).and_then(|v| {
        let parsed = v.parse::<i64>().ok();
        if parsed.is_none() {
            tracing::warn!(value = %v, "ignoring a malformed leader check time");
        }
        parsed
    });
    let sources = settings
        .get(LEADER_SOURCES)
        .map(|v| v.split(',').filter(|s| !s.is_empty()).map(str::to_owned).collect())
        .unwrap_or_default();
    let portrait_retries = settings.get(LEADER_PORTRAIT_RETRIES).map_or(0, |v| {
        v.parse().unwrap_or_else(|_| {
            tracing::warn!(value = %v, "ignoring a malformed portrait retry count");
            0
        })
    });
    CheckState {
        checked,
        sources,
        portrait_retries,
    }
}

fn remember(settings: &dyn SettingsStore, state: &CheckState) -> Result<(), String> {
    if let Some(checked) = state.checked {
        settings.set(LEADERS_CHECKED, &checked.to_string())?;
    }
    let sources: Vec<&str> = state.sources.iter().map(String::as_str).collect();
    settings.set(LEADER_SOURCES, &sources.join(","))?;
    settings.set(LEADER_PORTRAIT_RETRIES, &state.portrait_retries.to_string())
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
    let source = source().map_err(LeaderUpdateError::Other)?;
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
        if let Err(e) = remember(settings, &state) {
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
    use std::{cell::RefCell, collections::BTreeMap};

    use timtapper_catalog_fetch::CheckState;
    use timtapper_ui_shared::SettingsStore;

    #[derive(Default)]
    struct Memory(RefCell<BTreeMap<String, String>>);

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
        assert!(super::bundled().expect("parses").leaders.len() > 100);
    }

    #[test]
    fn state_round_trips_through_settings_and_bad_values_read_as_never() {
        let settings = Memory::default();
        let state = CheckState {
            checked: Some(1_800_000_000),
            sources: ["OP-01".to_owned(), "ST-01".to_owned()].into(),
            portrait_retries: 2,
        };
        super::remember(&settings, &state).expect("written");
        assert_eq!(super::recall(&settings), state);
        settings
            .set(timtapper_prefs::LEADERS_CHECKED, "yesterday")
            .expect("written");
        settings.set(timtapper_prefs::LEADER_SOURCES, "").expect("written");
        settings
            .set(timtapper_prefs::LEADER_PORTRAIT_RETRIES, "many")
            .expect("written");
        assert_eq!(super::recall(&settings), CheckState::default());
    }
}
