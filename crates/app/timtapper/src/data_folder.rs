/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 23:59:16.458588
+ Revised: 	2026/12/07 14:32:51.667791
*/

//! The data folder's one-time move on Windows (`timtapper_paths::prepare`), run first thing at start, before anything
//! opens a file in it, and WebView2's own folder put beside it. The outcome is logged; a failed move is also shown
//! on the first screen ([`problem`]), and that run uses the old folder.

use std::sync::OnceLock;

use timtapper_paths::{MigrateError, Migration};

static PROBLEM: OnceLock<MigrateError> = OnceLock::new();

/// Moves the old data folder if it is there; call before anything opens the data folder.
pub fn prepare() {
    match timtapper_paths::prepare() {
        Ok(Migration::Nothing) => {}
        Ok(Migration::Moved { from, to, leftovers }) => {
            tracing::info!(from = %from.display(), to = %to.display(), "data folder moved");
            for leftover in leftovers {
                tracing::warn!(%leftover, "left behind by the data folder's move");
            }
        }
        Ok(Migration::BothExist { old, new }) => {
            tracing::warn!(old = %old.display(), new = %new.display(), "an old data folder is still there, unused");
        }
        Err(err) => {
            tracing::error!(%err, "data folder not moved: this run uses the old one");
            let _ = PROBLEM.set(err);
        }
    }
    #[cfg(feature = "desktop")]
    forget_old_webview_folder();
}

/// Opens the log file in the data folder this run uses (after [`prepare`]: an open file in the old folder would
/// stop its move).
pub fn open_log() {
    match timtapper_paths::data_dir() {
        Ok(dir) => crate::logging::open_file(dir.path()),
        Err(err) => {
            crate::logging::no_file();
            tracing::warn!(%err, "no data folder: logging to the console only");
        }
    }
}

/// The failed move of this run, if any.
pub fn problem() -> Option<&'static MigrateError> {
    PROBLEM.get()
}

/// WebView2's folder (its cache and the page's storage, nothing of the app's data): `%LOCALAPPDATA%\Breren\timtapper`,
/// unless `WEBVIEW2_USER_DATA_FOLDER` names one (the tests' scratch folders), which WebView2 then uses.
#[cfg(feature = "desktop")]
pub fn webview_folder() -> Option<std::path::PathBuf> {
    if std::env::var_os("WEBVIEW2_USER_DATA_FOLDER").is_some() {
        return None;
    }
    let local = std::env::var_os("LOCALAPPDATA")?;
    Some(std::path::PathBuf::from(local).join("Breren").join("timtapper"))
}

/// Dioxus's default WebView2 folder (`%LOCALAPPDATA%\timtapper\EBWebView`), unused once the folder moved: a browser
/// cache, so deleted rather than moved. Its parent also holds the updater's downloads, so only `EBWebView` goes.
#[cfg(feature = "desktop")]
fn forget_old_webview_folder() {
    if webview_folder().is_none() {
        return;
    }
    let Some(local) = std::env::var_os("LOCALAPPDATA") else {
        return;
    };
    let old = std::path::PathBuf::from(local).join("timtapper").join("EBWebView");
    if !old.is_dir() {
        return;
    }
    match std::fs::remove_dir_all(&old) {
        Ok(()) => tracing::info!(old = %old.display(), "old WebView2 folder deleted"),
        Err(err) => tracing::warn!(old = %old.display(), %err, "old WebView2 folder not deleted"),
    }
}
