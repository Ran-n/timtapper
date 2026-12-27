/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:35:23.814474
+ Revised: 	2026/12/27 14:03:59.511140
*/

//! Opening this platform's store: the database file in the shared data folder, or on the web the bytes the
//! browser keeps (a new empty database on a first visit).

use std::rc::Rc;

use timtapper_events::StoreError;
use timtapper_storage::{SharedStore, SqliteStore};
use timtapper_ui_shared::SettingsStore;

use crate::catalog::Unsaved;

/// The store for this install, and on the web the revision of the browser's copy it was loaded at (0 on a first
/// visit and off the web).
///
/// # Errors
/// [`StoreError`] when the data folder or the database can't be opened.
#[cfg(not(target_arch = "wasm32"))]
#[expect(
    clippy::unused_async,
    reason = "one signature on every target; the web one awaits the browser's storage"
)]
pub async fn open() -> Result<(SqliteStore, u64), StoreError> {
    let path = timtapper_paths::db_path().map_err(|e| StoreError::Database(e.to_string()))?;
    Ok((SqliteStore::open_or_create(&path)?, 0))
}

/// The store for this browser.
///
/// # Errors
/// [`StoreError`] when the browser's storage or the database can't be opened.
#[cfg(target_arch = "wasm32")]
pub async fn open() -> Result<(SqliteStore, u64), StoreError> {
    let saved = timtapper_storage::browser::load()
        .await
        .map_err(|e| StoreError::Database(e.to_string()))?;
    if let Some(saved) = saved {
        tracing::info!(
            bytes = saved.bytes.len(),
            revision = saved.revision,
            "database loaded from browser storage"
        );
        Ok((SqliteStore::from_bytes(&saved.bytes)?, saved.revision))
    } else {
        tracing::info!("first visit: new database");
        Ok((SqliteStore::create_in_memory()?, 0))
    }
}

/// Whether this tab may open the database. On the web only the tab holding the browser's lock may: a second tab
/// would overwrite the first's saves. `false` means another tab holds it.
///
/// # Errors
/// The browser can't answer for its lock.
#[cfg(not(target_arch = "wasm32"))]
pub async fn claim_tab() -> Result<bool, String> {
    Ok(true)
}

/// Whether this tab may open the database (see the other target's).
///
/// # Errors
/// The browser can't answer for its lock.
#[cfg(target_arch = "wasm32")]
pub async fn claim_tab() -> Result<bool, String> {
    let claim = timtapper_storage::browser::claim_writer()
        .await
        .inspect_err(|e| tracing::error!(error = %e, "tab not claimed"))
        .map_err(|e| e.to_string())?;
    Ok(claim != timtapper_storage::browser::Claim::Refused)
}

/// The app's one database, shared by every screen, with the bundled leaders installed when due.
#[derive(Clone)]
pub struct Started {
    /// The store every screen shares.
    pub store: SharedStore,
    /// The install that the store didn't keep, or a setting it couldn't remember (the start went on): the person is
    /// told it.
    pub unsaved: Option<Unsaved>,
}

/// Opens the app's one database and installs the bundled leaders when due.
///
/// # Errors
/// Why it couldn't be opened, typed so the start screen words it in the person's language (`start_sentence`).
pub async fn open_shared(settings: Rc<dyn SettingsStore>) -> Result<Started, StoreError> {
    let started = start(settings).await;
    #[cfg(not(target_arch = "wasm32"))]
    if let Err(error) = &started {
        tracing::warn!(%error, "the database didn't open: checking for updates");
        crate::updates::data_not_opened();
    }
    started
}

async fn start(settings: Rc<dyn SettingsStore>) -> Result<Started, StoreError> {
    let opened = open().await;
    #[cfg(not(target_arch = "wasm32"))]
    if let Err(StoreError::Older(revision)) = &opened {
        tracing::warn!(
            revision,
            "the database is from an older version: the Python app upgrades it first"
        );
    }
    let (store, revision) = opened?;
    let mut shared = SharedStore::new(store);
    shared.loaded_at(revision);
    let unsaved = crate::catalog::install_if_due(&mut shared, settings.as_ref()).await?;
    Ok(Started { store: shared, unsaved })
}

/// The sentence the start screen shows for a database that couldn't be opened, in `lang`.
#[must_use]
pub fn start_sentence(error: &StoreError, lang: timtapper_i18n::Lang) -> String {
    timtapper_ui_shared::open_error_sentence(error, &|english: &str| lang.translate(english))
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use timtapper_events::StoreError;
    use timtapper_i18n::Lang;

    use super::start_sentence;

    #[test]
    fn a_database_that_will_not_open_is_not_told_as_a_failed_save() {
        let open = StoreError::Database("disk gone".into());
        assert_eq!(
            start_sentence(&open, Lang::En),
            "timtapper could not open its database. Close any other copy of Timtapper, then start it again."
        );
        assert!(!start_sentence(&open, Lang::En).contains("Could not save"));
    }

    #[test]
    fn a_start_failure_is_told_in_the_language_chosen() {
        let stale = StoreError::Stale;
        assert!(
            start_sentence(&stale, Lang::Es).starts_with("Tus datos cambiaron en otra pestaña"),
            "{}",
            start_sentence(&stale, Lang::Es)
        );
        assert!(start_sentence(&stale, Lang::En).starts_with("Your data changed in another tab"));
    }
}
