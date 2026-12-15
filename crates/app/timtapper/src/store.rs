/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:35:23.814474
+ Revised: 	2026/12/15 11:36:56.751950
*/

//! Opening this platform's store: the database file in the shared data folder, or on the web the bytes the
//! browser keeps (a new empty database on a first visit).

use timtapper_events::StoreError;
use timtapper_storage::{SharedStore, SqliteStore};

/// The store for this install.
///
/// # Errors
/// [`StoreError`] when the data folder or the database can't be opened.
#[cfg(not(target_arch = "wasm32"))]
#[expect(
    clippy::unused_async,
    reason = "one signature on every target; the web one awaits the browser's storage"
)]
pub async fn open() -> Result<SqliteStore, StoreError> {
    let path = timtapper_paths::db_path().map_err(|e| StoreError::Database(e.to_string()))?;
    SqliteStore::open_or_create(&path)
}

/// The store for this browser.
///
/// # Errors
/// [`StoreError`] when the browser's storage or the database can't be opened.
#[cfg(target_arch = "wasm32")]
pub async fn open() -> Result<SqliteStore, StoreError> {
    let saved = timtapper_storage::browser::load()
        .await
        .map_err(|e| StoreError::Database(e.to_string()))?;
    if let Some(bytes) = saved {
        tracing::info!(bytes = bytes.len(), "database loaded from browser storage");
        SqliteStore::from_bytes(&bytes)
    } else {
        tracing::info!("first visit: new database");
        SqliteStore::create_in_memory()
    }
}

/// The app's one database, shared by every screen, with the bundled leaders installed and kept.
///
/// # Errors
/// Why it couldn't be opened, for the start screen.
pub async fn open_shared() -> Result<SharedStore, String> {
    let opened = open().await;
    #[cfg(not(target_arch = "wasm32"))]
    if let Err(StoreError::Newer(revision)) = &opened {
        tracing::warn!(revision, "the database is from a newer version: checking for updates");
        crate::updates::met_newer_data();
    }
    #[cfg(not(target_arch = "wasm32"))]
    if let Err(StoreError::Older(revision)) = &opened {
        tracing::warn!(
            revision,
            "the database is from an older version: the Python app upgrades it first"
        );
    }
    let mut store = SharedStore::new(opened.map_err(|e| e.to_string())?);
    if crate::catalog::install(&mut store)? {
        store.keep().await.map_err(|e| e.to_string())?;
    }
    Ok(store)
}
