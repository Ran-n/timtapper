/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:44.798637
+ Revised: 	2026/12/05 22:26:56.027809
*/

//! The language and look the app shows (`ui/context.py`'s language and theme parts): three signals every screen
//! reads, so a change in Settings redraws what depends on it and nothing else. Choices are remembered through
//! [`crate::SettingsStore`]; one that can't be saved still applies until the app restarts, and the person is told.

use dioxus::prelude::*;
use timtapper_i18n::{Lang, Translate};

use timtapper_prefs::{LANGUAGE, THEME, THEME_MODE};

use crate::{AppTheme, Mode, get_theme};

/// The language, theme and mode on screen. Provided once by the shell; read with [`use_appearance`].
#[derive(Clone, Copy, PartialEq)]
pub struct Appearance {
    /// The language the app speaks.
    pub lang: Signal<Lang>,
    /// The chosen theme.
    pub theme: Signal<&'static AppTheme>,
    /// System, Light or Dark.
    pub mode: Signal<Mode>,
}

impl Appearance {
    /// The appearance remembered in `settings`; the system language (`system`) and the defaults for what wasn't.
    #[must_use]
    pub fn remembered(
        settings: &dyn crate::SettingsStore,
        system_lang: Option<&str>,
    ) -> (Lang, &'static AppTheme, Mode) {
        let lang = timtapper_i18n::pick(settings.get(LANGUAGE).as_deref(), system_lang);
        let theme = get_theme(settings.get(THEME).as_deref());
        let mode = Mode::from_key(settings.get(THEME_MODE).as_deref());
        (lang, theme, mode)
    }

    /// Looks `english` up in the language on screen (and subscribes the caller to language changes).
    #[must_use]
    pub fn tr(&self, english: &str) -> String {
        (self.lang)().translate(english)
    }

    /// Runs `f` with a [`Translate`] for the language on screen.
    pub fn with_tr<T>(&self, f: impl FnOnce(Translate<'_>) -> T) -> T {
        let lang = (self.lang)();
        f(&move |s: &str| lang.translate(s))
    }
}

/// The app's [`Appearance`].
///
/// # Panics
/// Outside the shell, which provides it.
#[must_use]
pub fn use_appearance() -> Appearance {
    use_context()
}

/// The actions Settings changes the appearance with: they apply at once and are remembered.
#[derive(Clone, Copy)]
pub struct AppearanceActions {
    appearance: Appearance,
}

impl AppearanceActions {
    /// Speak `lang` from now on.
    pub fn set_lang(mut self, lang: Lang) {
        self.appearance.lang.set(lang);
        tracing::info!(lang = lang.code(), "language set");
        remember(LANGUAGE, lang.code(), self.appearance);
    }

    /// Show `theme` from now on.
    pub fn set_theme(mut self, theme: &'static AppTheme) {
        self.appearance.theme.set(theme);
        tracing::info!(theme = theme.key, "theme set");
        remember(THEME, theme.key, self.appearance);
    }

    /// Show `mode` from now on.
    pub fn set_mode(mut self, mode: Mode) {
        self.appearance.mode.set(mode);
        tracing::info!(mode = mode.key(), "theme mode set");
        remember(THEME_MODE, mode.key(), self.appearance);
    }
}

/// The actions that change the appearance.
#[must_use]
pub fn use_appearance_actions() -> AppearanceActions {
    AppearanceActions {
        appearance: use_appearance(),
    }
}

fn remember(key: &str, value: &str, appearance: Appearance) {
    let services = consume_context::<crate::Services>();
    if let Err(e) = services.settings.set(key, value) {
        tracing::warn!(key, error = %e, "setting not saved");
        let notifier = consume_context::<crate::Notifier>();
        notifier.error(appearance.tr("Could not save this setting — it applies until the app restarts"));
    }
}
