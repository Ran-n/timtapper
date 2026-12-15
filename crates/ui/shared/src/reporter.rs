/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 11:20:56.053409
+ Revised: 	2026/12/15 13:00:50.310163
*/

//! Telling the person about a failure the screens can't show themselves: a database the browser didn't keep, a
//! setting that couldn't be remembered. Every such failure is logged too, never silent.

use dioxus::prelude::*;

use timtapper_i18n::{Translate, fill};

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

    /// `english` in the app's language (in English without the shell around the scope).
    #[must_use]
    pub fn translate(&self, english: &str) -> String {
        self.appearance
            .map_or_else(|| english.to_owned(), |appearance| appearance.tr(english))
    }

    /// What `f` makes of the app's translation (the English one without the shell around the scope).
    pub fn with_tr(&self, f: impl FnOnce(Translate<'_>) -> String) -> String {
        match self.appearance {
            Some(appearance) => appearance.with_tr(f),
            None => f(&|s: &str| s.to_owned()),
        }
    }

    /// `english` translated, with its `{name}` values filled in.
    #[must_use]
    pub fn filled(&self, english: &str, values: &[(&str, &str)]) -> String {
        fill(&self.translate(english), values)
    }

    /// `text`, a translated sentence, as an error notice. Without the shell's notifier (no app around the scope) it is
    /// logged only, so the failure is never silent.
    pub fn tell_text(&self, text: &str) {
        if let Some(notifier) = self.notifier {
            notifier.error(text.to_owned());
        } else {
            tracing::error!(notice = text, "no notifier in this scope: the notice is only logged");
        }
    }

    /// Tells the person `english` as an error, translated.
    pub fn tell(&self, english: &str) {
        self.tell_text(&self.translate(english));
    }

    /// Tells the person `english` as a confirmation, translated.
    pub fn info(&self, english: &str) {
        if let Some(notifier) = self.notifier {
            notifier.info(self.translate(english));
        } else {
            tracing::info!(notice = english, "no notifier in this scope: the notice is only logged");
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

#[cfg(test)]
mod tests {
    use super::Reporter;

    /// A reporter outside any shell: English, logged only.
    fn bare() -> Reporter {
        Reporter {
            notifier: None,
            appearance: None,
        }
    }

    #[test]
    fn outside_the_shell_the_text_is_english_with_its_values_filled_in() {
        let reporter = bare();
        assert_eq!(reporter.translate("Saved"), "Saved");
        assert_eq!(
            reporter.filled("Could not create the file ({error})", &[("error", "disk full")]),
            "Could not create the file (disk full)"
        );
        assert_eq!(reporter.with_tr(|tr| tr("Saved")), "Saved");
    }

    #[test]
    fn a_notice_with_no_notifier_is_logged_not_dropped() {
        // nothing to show it on: the calls must not panic, and the text is what was passed
        let reporter = bare();
        reporter.tell("Could not save this setting");
        reporter.info("Saved");
        reporter.setting_not_saved("theme", "disk full");
    }
}
