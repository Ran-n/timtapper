/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:33.412544
+ Revised: 	2026/12/15 12:49:58.182723
*/

//! Remembered settings for this install: a JSON file in the data folder, or the browser's local storage on the web.
//! A settings file that can't be read is logged, copied aside (`settings.unreadable.json`) and started over, so the
//! app still opens (in the system's language and the default look); the first setting saved replaces the broken file. On the first start after the
//! upgrade from the Python app, the language, theme and mode it kept are carried over (`timtapper_prefs::legacy`).

use std::cell::RefCell;

use timtapper_prefs::Prefs;
use timtapper_prefs::legacy::{self, CarryOver};
use timtapper_ui_shared::SettingsStore;
use timtapper_ui_shared::{Mode, themes};

/// The app's [`SettingsStore`].
pub struct AppSettings(RefCell<Prefs>);

thread_local! {
    /// The settings the desktop launch opened before the app starts, for the app to take instead of reading the file
    /// again. Both run on the UI thread.
    static OPENED_AT_LAUNCH: RefCell<Option<AppSettings>> = const { RefCell::new(None) };
}

/// Keeps `settings` for the app's first screen to take ([`take_or_open`]); the desktop launch does so.
#[cfg(all(feature = "desktop", not(target_os = "android")))]
pub fn keep_for_app(settings: AppSettings) {
    OPENED_AT_LAUNCH.with(|slot| *slot.borrow_mut() = Some(settings));
}

/// The settings the launch kept, else the settings opened now (a launch that opened none, as on Android).
pub fn take_or_open() -> AppSettings {
    OPENED_AT_LAUNCH
        .with(|slot| slot.borrow_mut().take())
        .unwrap_or_else(AppSettings::open)
}

impl AppSettings {
    /// This install's settings.
    pub fn open() -> Self {
        let mut prefs = open_prefs();
        if legacy::wanted(&prefs) {
            log_carry_over(&legacy::carry_over(&mut prefs, python_settings(), &known));
        }
        Self(RefCell::new(prefs))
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
        keep_unreadable(&path);
        Prefs::empty(&path)
    })
}

/// A copy of the unreadable settings file beside it (`settings.unreadable.json`), before the first save replaces it:
/// a file that was only locked for a moment, or one to look into, isn't lost.
#[cfg(not(target_arch = "wasm32"))]
fn keep_unreadable(path: &std::path::Path) {
    if !path.exists() {
        return;
    }
    let copy = path.with_extension("unreadable.json");
    match std::fs::copy(path, &copy) {
        Ok(_) => tracing::warn!(copy = %copy.display(), "the unreadable settings were kept"),
        Err(e) => tracing::error!(error = %e, "the unreadable settings couldn't be kept: the next save replaces them"),
    }
}

#[cfg(target_arch = "wasm32")]
fn open_prefs() -> Prefs {
    Prefs::open().unwrap_or_else(|e| {
        tracing::warn!(error = %e, "browser storage unavailable: settings last only for this visit");
        Prefs
    })
}

/// Whether this app knows `value` for the setting `key`: a language, theme or mode it offers.
fn known(key: &str, value: &str) -> bool {
    match key {
        timtapper_prefs::LANGUAGE => timtapper_i18n::Lang::from_code(value).is_some(),
        timtapper_prefs::THEME => themes().iter().any(|theme| theme.key == value),
        timtapper_prefs::THEME_MODE => Mode::ALL.iter().any(|mode| mode.key() == value),
        _ => false,
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn python_settings() -> legacy::Found {
    timtapper_paths::python_settings().map_or(Ok(None), |path| legacy::read_file(&path))
}

#[cfg(target_arch = "wasm32")]
fn python_settings() -> legacy::Found {
    legacy::read_web()
}

fn log_carry_over(outcome: &CarryOver) {
    match outcome {
        CarryOver::AlreadyDone => {}
        CarryOver::NoStore => tracing::info!("no settings from the Python app to carry over"),
        CarryOver::Unreadable(why) => {
            tracing::info!(error = %why, "the Python app's settings could not be read: none carried over");
        }
        CarryOver::Carried { saved, skipped } => {
            for (key, value) in skipped {
                tracing::warn!(
                    key,
                    value,
                    "a setting from the Python app this version doesn't know: skipped"
                );
            }
            tracing::info!(?saved, "settings carried over from the Python app");
        }
        CarryOver::SaveFailed(why) => {
            tracing::error!(error = %why, "the Python app's settings could not be saved: tried again next start");
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    #[test]
    fn an_unreadable_settings_file_is_kept_aside_before_it_is_replaced() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("settings.json");
        std::fs::write(&path, b"{ not json").expect("write");
        super::keep_unreadable(&path);
        let kept = dir.path().join("settings.unreadable.json");
        assert_eq!(std::fs::read(kept).expect("kept"), b"{ not json");
        // nothing to keep when there is no file
        super::keep_unreadable(&dir.path().join("absent.json"));
        assert!(!dir.path().join("absent.unreadable.json").exists());
    }
}
