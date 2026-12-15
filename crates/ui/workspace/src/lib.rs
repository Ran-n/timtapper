/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:46.859612
+ Revised: 	2026/12/15 11:20:59.567065
*/

//! The shell every screen sits in (`ui/app.py`): it provides the appearance, notices and the confirm dialog to every
//! screen, puts the theme on the page as CSS variables (so a change of theme or mode restyles without redrawing),
//! and routes between the tabs and an event. The app provides [`timtapper_ui_shared::Services`] before it.

mod back;
mod driver;
mod event_route;
mod routes;
mod scroll;
mod shell;
mod stats_route;

use dioxus::prelude::*;
use dioxus::router::RouterConfig;
use timtapper_i18n::Lang;
use timtapper_ui_shared::{
    AppTheme, Appearance, ConfirmDialog, Confirmer, Draft, LeaderPickerSheet, Mode, Notices, Notifier, Picker,
    SHARED_CSS, font_faces, provide_leaders, use_appearance,
};

pub use back::Trail;
pub use routes::{Route, Tab};

/// The appearance the app opens in: what was remembered, else the system's language and the defaults.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Opening {
    /// The language.
    pub lang: Lang,
    /// The theme.
    pub theme: &'static AppTheme,
    /// The mode.
    pub mode: Mode,
    /// A problem met before the UI ran (the data folder couldn't be moved), shown once as an error notice.
    pub problem: Option<&'static str>,
}

/// The whole UI: the shell's contexts, the theme and the routed screens.
#[component]
pub fn Workspace(opening: Opening) -> Element {
    use_context_provider(|| Appearance {
        lang: Signal::new(opening.lang),
        theme: Signal::new(opening.theme),
        mode: Signal::new(opening.mode),
    });
    let notifier = use_context_provider(Notifier::new);
    use_hook(|| {
        if let Some(problem) = opening.problem {
            notifier.error(problem);
        }
    });
    let confirmer = use_context_provider(Confirmer::new);
    use_context_provider(Draft::new);
    let picker = use_context_provider(Picker::new);
    let trail = use_context_provider(|| Signal::new(Trail::default()));
    provide_leaders();
    let generation = driver::use_driver();
    rsx! {
        Look {}
        // one keyed router: a new generation (a test's reset) rebuilds every screen
        for generation in [generation] {
            Router::<Route> { key: "{generation}", config: move |()| router_config(trail, picker, confirmer) }
        }
        Notices {}
        ConfirmDialog {}
        LeaderPickerSheet {}
    }
}

/// The router's settings: every route change is recorded for Back, and closes the sheet and the dialog opened on the
/// screen left. They belong to that screen, so a Back press must not leave them open over the screen it returns to
/// (the picker would then apply to the old event).
fn router_config(trail: Signal<Trail>, picker: Picker, confirmer: Confirmer) -> RouterConfig<Route> {
    RouterConfig::default().on_update(move |ctx| {
        let route = ctx.current();
        let mut trail = trail;
        trail.write().visit(&route);
        picker.dismiss();
        confirmer.close();
        None
    })
}

/// The page's style: the fonts, the shared and every screen's stylesheet, the theme's variables for the mode, plus
/// the mode as a class so styles that preview other palettes (Settings' swatches) know which brightness is on screen.
#[component]
fn Look() -> Element {
    let appearance = use_appearance();
    let theme = (appearance.theme)();
    let mode = (appearance.mode)();
    let lang = (appearance.lang)();
    let css = format!("{} {}", font_faces(), theme.css(mode));
    let class = format!("mode-{}", mode.key());
    use_effect(use_reactive!(|class, lang| set_root_attributes(&class, lang)));
    use_hook(say_system_brightness);
    // a plain element, not `document::Style`: that one is put in the head once and never updated, so a new theme
    // or mode would not restyle the page
    // every screen's stylesheet from the start (each screen names its own too; Dioxus adds an href once), so a
    // tab opened for the first time is never drawn before its styles arrive
    rsx! {
        document::Stylesheet { href: SHARED_CSS }
        document::Stylesheet { href: timtapper_ui_events::EVENTS_CSS }
        document::Stylesheet { href: timtapper_ui_event::EVENT_CSS }
        document::Stylesheet { href: timtapper_ui_stats::STATS_CSS }
        document::Stylesheet { href: timtapper_ui_simulator::SIMULATOR_CSS }
        document::Stylesheet { href: timtapper_ui_settings::SETTINGS_CSS }
        style { "data-testid": "theme-style", {css} }
    }
}

/// Android's web view takes `prefers-color-scheme` from the app's light theme, not the phone: the page root's
/// `data-system` says the phone's dark mode at start, and the activity keeps it current (`packaging/android/
/// MainActivity.kt`). Other platforms' `prefers-color-scheme` already follows the system.
fn say_system_brightness() {
    #[cfg(target_os = "android")]
    match timtapper_android::system_dark() {
        Ok(dark) => {
            let brightness = if dark { "dark" } else { "light" };
            document::eval(&format!("document.documentElement.dataset.system = '{brightness}'"));
        }
        Err(error) => tracing::warn!(%error, "the phone's dark mode is unknown: System mode shows light"),
    }
}

/// Puts the mode's class and the language on the page's root element, where every style and screen reader sees
/// them.
fn set_root_attributes(class: &str, lang: Lang) {
    let script = format!(
        "document.documentElement.className = '{class}'; document.documentElement.lang = '{}';",
        lang.code()
    );
    document::eval(&script);
}
