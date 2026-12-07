/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:33.412544
+ Revised: 	2026/12/05 22:26:54.242264
*/

//! Remembered settings for this install: a JSON file in the data folder, or the browser's local storage on the web.
//! A settings file that can't be read is logged and started over, so the app still opens (in the system's
//! language and the default look); the first setting saved replaces the broken file.

use std::cell::RefCell;

use timtapper_prefs::Prefs;
use timtapper_ui_shared::SettingsStore;

/// The app's [`SettingsStore`].
pub struct AppSettings(RefCell<Prefs>);

impl AppSettings {
    /// This install's settings.
    pub fn open() -> Self {
        Self(RefCell::new(open_prefs()))
    }
}

impl SettingsStore for AppSettings {
    fn get(&self, key: &str) -> Option<String> {
        self.0.borrow().get(key)
    }

    fn set(&self, key: &str, value: &str) -> Result<(), String> {
        self.0.borrow_mut().set(key, value)
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn open_prefs() -> Prefs {
    let path = match timtapper_paths::data_dir() {
        Ok(dir) => dir.path().join("settings.json"),
        Err(e) => {
            tracing::error!(error = %e, "no data folder: settings kept in the temporary folder");
            std::env::temp_dir().join("timtapper-settings.json")
        }
    };
    Prefs::open(&path).unwrap_or_else(|e| {
        tracing::warn!(error = %e, "settings unreadable, starting over");
        Prefs::empty(&path)
    })
}

#[cfg(target_arch = "wasm32")]
fn open_prefs() -> Prefs {
    Prefs::open().unwrap_or_else(|e| {
        tracing::warn!(error = %e, "browser storage unavailable: settings last only for this visit");
        Prefs
    })
}
