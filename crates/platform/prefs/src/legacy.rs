/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/08 06:32:18.480112
+ Revised: 	2026/12/15 13:51:15.742196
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

/// The key the carry-over marks itself done under, so later starts never look again. An unreadable store doesn't mark
/// it: the next start reads the store again.
pub const PYTHON_CHECKED: &str = "python_settings_checked";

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
    /// An earlier start already looked, or this install already holds its own choices: nothing read.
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
    /// The values were found but couldn't be saved: they apply from the next start that can save them.
    SaveFailed(String),
}

/// Whether the carry-over still has to run: never marked done, and no choice of this app's own saved yet.
#[must_use]
pub fn wanted(prefs: &Prefs) -> bool {
    prefs.get(PYTHON_CHECKED).is_none() && CARRIED.iter().all(|(_, key)| prefs.get(key).is_none())
}

/// Saves into `prefs` each value of `found` that `known` accepts (called with the Rust key and the value), then
/// marks the carry-over done, so it runs once. Does nothing when it isn't [`wanted`].
pub fn carry_over(prefs: &mut Prefs, found: Found, known: &dyn Fn(&str, &str) -> bool) -> CarryOver {
    if !wanted(prefs) {
        return CarryOver::AlreadyDone;
    }
    let outcome = match found {
        Ok(None) => CarryOver::NoStore,
        // a store that couldn't be read may be readable at the next start (a file another program held): not done
        Err(why) => return CarryOver::Unreadable(why),
        Ok(Some(values)) => save(prefs, &values, known),
    };
    if let Err(why) = prefs.set(PYTHON_CHECKED, "1") {
        return match outcome {
            CarryOver::Carried { .. } | CarryOver::SaveFailed(_) => CarryOver::SaveFailed(why),
            other => other,
        };
    }
    outcome
}

fn save(prefs: &mut Prefs, values: &BTreeMap<String, String>, known: &dyn Fn(&str, &str) -> bool) -> CarryOver {
    let (mut saved, mut skipped) = (Vec::new(), Vec::new());
    for (python, rust) in CARRIED {
        let Some(value) = values.get(python) else { continue };
        if !known(rust, value) {
            skipped.push((rust, value.clone()));
            continue;
        }
        if let Err(why) = prefs.set(rust, value) {
            return CarryOver::SaveFailed(why);
        }
        saved.push(rust);
    }
    CarryOver::Carried { saved, skipped }
}
