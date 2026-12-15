/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 11:20:56.053409
+ Revised: 	2026/12/15 11:25:19.374204
*/

//! Telling the person about a failure the screens can't show themselves: a database the browser didn't keep, a
//! setting that couldn't be remembered. Every such failure is logged too, never silent.

use dioxus::prelude::*;

use crate::{Appearance, Notifier, services::SettingsStore};

/// Where a failure is told: the notifier and language of the scope it was taken in. A task that outlives its screen
/// takes it before it starts, because a task in the root scope can't find the shell's contexts.
#[derive(Clone, Copy)]
pub struct Reporter {
    notifier: Option<Notifier>,
    appearance: Option<Appearance>,
}

impl Reporter {
    /// The reporter of the calling scope.
    #[must_use]
    pub fn here() -> Self {
        Self {
            notifier: try_consume_context::<Notifier>(),
            appearance: try_consume_context::<Appearance>(),
        }
    }

    /// Tells the person `english` as an error, translated. Without the shell's notifier (no app around the scope)
    /// it is logged only, so the failure is never silent.
    pub fn tell(&self, english: &str) {
        if let (Some(notifier), Some(appearance)) = (self.notifier, self.appearance) {
            notifier.error(appearance.tr(english));
        } else {
            tracing::error!(notice = english, "no notifier in this scope: the notice is only logged");
        }
    }

    /// A setting that couldn't be remembered: logged with why, and told (it applies until the app restarts).
    pub fn setting_not_saved(&self, key: &str, why: &str) {
        tracing::warn!(key, error = why, "setting not saved");
        self.tell(SETTING_NOT_SAVED);
    }
}

/// The notice for a setting that couldn't be remembered: the same wording the appearance uses.
const SETTING_NOT_SAVED: &str = "Could not save this setting — it applies until the app restarts";

/// Remembers `value` under `key`; a failure is logged and told to the person. Called from a screen's scope.
pub fn remember_setting(settings: &dyn SettingsStore, key: &str, value: &str) {
    if let Err(why) = settings.set(key, value) {
        Reporter::here().setting_not_saved(key, &why);
    }
}
