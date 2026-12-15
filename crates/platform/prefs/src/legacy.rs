/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/08 06:32:18.480112
+ Revised: 	2026/12/15 15:46:57.095388
*/

//! The Python app's settings, carried over once on the first start after the upgrade.
//!
//! The Python app (1.5.0 and before) kept the language, theme and mode through Flet's `SharedPreferences`, which is
//! Flutter's `shared_preferences` plugin through its legacy `SharedPreferences.getInstance()` API
//! (`flet/lib/src/services/shared_preferences.dart`). The plugin puts `flutter.` before every key, so the three
//! values are `flutter.timtapper.lang` (`"es"`), `flutter.timtapper.palette` (`"nord"`) and
//! `flutter.timtapper.theme` (the mode, `"dark"`; the key predates named themes). Each platform keeps them in its own
//! store, recorded from real installs:
//!
//! - Windows: `%APPDATA%\Your Company\Timtapper\shared_preferences.json`, one JSON object, text values as they are
//!   (`{"flutter.timtapper.palette":"catppuccin","flutter.timtapper.leaders_checked":"2026-10-19T…"}`); the data
//!   folder's move to Breren's folder leaves this file where it is.
//! - Android: `<app data>/shared_prefs/FlutterSharedPreferences.xml`, the folder beside the files folder, Android's
//!   own `SharedPreferences` file (`<string name="flutter.timtapper.lang">es</string>` inside `<map>`).
//! - Web: the page's local storage, each value JSON-encoded (`flutter.timtapper.lang` → `"es"`, quotes included).
//!
//! The Rust app keeps the same values (the same theme and mode names) under `lang`, `theme` and `theme_mode`.

mod stores;

use std::collections::BTreeMap;

use crate::{LANGUAGE, Prefs, THEME, THEME_MODE};

#[cfg(not(target_arch = "wasm32"))]
pub use stores::read_file;
#[cfg(target_arch = "wasm32")]
pub use stores::read_web;
pub use stores::{from_json, from_web_value, from_xml};

/// The key the carry-over records its state under: [`DONE`] once every value is saved, [`PENDING`] after a save failed
/// (the next start saves what is still missing), absent before the first look. An unreadable store leaves it as it was,
/// so the next start reads the store again.
pub const PYTHON_CHECKED: &str = "python_settings_checked";
/// The marker's value once every carried value is saved, so later starts never look again.
pub const DONE: &str = "1";
/// The marker's value after a save failed: the next start carries over the values that are still missing.
pub const PENDING: &str = "pending";

/// Where the carried values are saved: [`Prefs`], or a stand-in in tests.
pub trait Store {
    /// The value under `key`.
    fn get(&self, key: &str) -> Option<String>;
    /// Saves `value` under `key`.
    ///
    /// # Errors
    /// Why it couldn't be saved.
    fn set(&mut self, key: &str, value: &str) -> Result<(), String>;
}

impl Store for Prefs {
    fn get(&self, key: &str) -> Option<String> {
        Prefs::get(self, key)
    }

    fn set(&mut self, key: &str, value: &str) -> Result<(), String> {
        Prefs::set(self, key, value)
    }
}

/// Each Python key (as the plugin stored it) and the Rust key its value goes to.
pub const CARRIED: [(&str, &str); 3] = [
    ("flutter.timtapper.lang", LANGUAGE),
    ("flutter.timtapper.palette", THEME),
    ("flutter.timtapper.theme", THEME_MODE),
];

/// What the Python app left: its values by key; none when it left no store.
pub type Found = Result<Option<BTreeMap<String, String>>, String>;

/// What the carry-over did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CarryOver {
    /// An earlier start already finished the carry-over (its marker is [`DONE`]): nothing read.
    AlreadyDone,
    /// The Python app left no settings here.
    NoStore,
    /// The Python store couldn't be read; nothing changed.
    Unreadable(String),
    /// The Rust keys saved, and each value skipped because this app doesn't know it (`key`, `value`).
    Carried {
        /// The Rust keys now holding the Python values.
        saved: Vec<&'static str>,
        /// The Python values this app doesn't know, by Rust key.
        skipped: Vec<(&'static str, String)>,
    },
    /// A value couldn't be saved (the reason is given): the carry-over is [`PENDING`], so the next start saves the
    /// values still missing, and the values saved before the failure stay.
    SaveFailed(String),
}

/// Whether the carry-over still has to run: until its marker says [`DONE`]. The decision is the marker's alone: a
/// [`PENDING`] marker, or none at all (the run that failed to save also failed to record it), carries again whatever
/// is still missing. A value already saved is never overwritten, so a value saved before a failure stays, and a value
/// the person chose since is kept whatever the marker says.
#[must_use]
pub fn wanted<S: Store>(prefs: &S) -> bool {
    prefs.get(PYTHON_CHECKED).as_deref() != Some(DONE)
}

/// Saves into `prefs` each value of `found` that `known` accepts (called with the Rust key and the value). A value
/// already saved (by an earlier attempt, or chosen since) is left as it is. The carry-over is marked [`DONE`] only once
/// every value is saved; a failed save marks it [`PENDING`]. Does nothing when it isn't [`wanted`].
pub fn carry_over<S: Store>(prefs: &mut S, found: Found, known: &dyn Fn(&str, &str) -> bool) -> CarryOver {
    if !wanted(prefs) {
        return CarryOver::AlreadyDone;
    }
    let outcome = match found {
        Ok(None) => CarryOver::NoStore,
        // a store that couldn't be read may be readable at the next start (a file another program held): not done
        Err(why) => return CarryOver::Unreadable(why),
        Ok(Some(values)) => save(prefs, &values, known),
    };
    match outcome {
        CarryOver::SaveFailed(why) => match prefs.set(PYTHON_CHECKED, PENDING) {
            Ok(()) => CarryOver::SaveFailed(why),
            Err(marker) => CarryOver::SaveFailed(format!("{why}; and the retry isn't recorded: {marker}")),
        },
        other => match prefs.set(PYTHON_CHECKED, DONE) {
            Ok(()) => other,
            Err(why) => CarryOver::SaveFailed(why),
        },
    }
}

fn save<S: Store>(prefs: &mut S, values: &BTreeMap<String, String>, known: &dyn Fn(&str, &str) -> bool) -> CarryOver {
    let (mut saved, mut skipped) = (Vec::new(), Vec::new());
    for (python, rust) in CARRIED {
        let Some(value) = values.get(python) else { continue };
        if !known(rust, value) {
            skipped.push((rust, value.clone()));
            continue;
        }
        if prefs.get(rust).is_some() {
            continue; // saved by an earlier attempt, or chosen in this app since: kept
        }
        if let Err(why) = prefs.set(rust, value) {
            return CarryOver::SaveFailed(why);
        }
        saved.push(rust);
    }
    CarryOver::Carried { saved, skipped }
}
