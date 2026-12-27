/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:32.945049
+ Revised: 	2026/12/27 14:03:58.917147
*/

//! The root component: on the web, first checks that this tab is the one allowed to open the database (another tab
//! gets a line saying so and opens nothing); then opens the database once, wires the real services (settings,
//! pictures, the leader update, the share cards) and hands them to the workspace, the UI. While the database opens it
//! shows a line; if it can't be opened it says why, in the language the app would have spoken.

use std::rc::Rc;

use dioxus::prelude::*;
use timtapper_events::StoreError;
use timtapper_storage::SharedStore;
use timtapper_ui_shared::{
    AppFacts, Appearance, BackgroundChange, Build, NoticeOnce, SHARED_CSS, Services, SettingsStore, UpdateBanner,
    UpdateLink, font_faces, join_sentences,
};
use timtapper_ui_workspace::{Opening, Workspace};

use crate::{
    cards::AppCards,
    catalog::{AppLeaderUpdates, Background, Unsaved},
    portraits::AppPortraits,
};

/// The app.
#[component]
pub fn App() -> Element {
    #[cfg(all(feature = "desktop", not(target_os = "android")))]
    crate::start_window::use_reveal_when_painted();
    #[cfg(all(feature = "desktop", not(target_os = "android")))]
    crate::bundle::use_appended_assets();
    #[cfg(target_os = "android")]
    crate::phone_assets::use_typed_assets();
    let settings: Rc<dyn SettingsStore> = use_hook(|| Rc::new(crate::settings::take_or_open()));
    #[cfg(not(target_arch = "wasm32"))]
    crate::updates::use_updater(Rc::clone(&settings));
    let claimed = use_resource(crate::store::claim_tab);
    let opening = use_hook(|| opening_for(settings.as_ref()));
    let state = claimed.read().clone();
    match state {
        None => rsx! {
            StartLine { opening, text: opening.lang.translate("Opening…") }
        },
        Some(Err(_)) => rsx! {
            StartLine { opening, text: open_failed_text(opening.lang),
                UpdateLink { lang: opening.lang }
            }
        },
        // another tab has the database: this one doesn't open it, so its saves can't overwrite that tab's
        Some(Ok(false)) => rsx! {
            StartLine {
                opening,
                text: opening.lang.translate("Timtapper is open in another tab. Close it, then reload this one."),
            }
        },
        Some(Ok(true)) => rsx! { Opened { settings: Settings(settings), opening } },
    }
}

/// Opens the database once this tab may, then shows the workspace (or why the database can't be opened).
#[component]
fn Opened(settings: Settings, opening: Opening) -> Element {
    let for_store = settings.clone();
    let opened = use_resource(move || {
        let settings = Rc::clone(&for_store.0);
        let lang = opening.lang;
        async move {
            crate::store::open_shared(settings)
                .await
                .inspect_err(|e| tracing::error!(error = %e, "database not opened"))
                .map_err(|e| crate::store::start_sentence(&e, lang))
        }
    });
    let state = opened.read().clone();
    match state {
        None => rsx! {
            StartLine { opening, text: opening.lang.translate("Opening…") }
        },
        Some(Err(err)) => rsx! {
            StartLine {
                opening,
                text: err,
                UpdateLink { lang: opening.lang }
            }
        },
        Some(Ok(started)) => {
            let (unsaved, opening) = told_at_start(started.unsaved, opening);
            rsx! {
                Ready {
                    store: Shared(started.store),
                    unsaved,
                    settings,
                    opening,
                }
            }
        }
    }
}

/// Splits the start's unsaved install: a refused change is the shell's to tell; a setting that couldn't be remembered
/// is told as the workspace's start problem (the notice it shows once), in the language the app opens in.
fn told_at_start(unsaved: Option<Unsaved>, opening: Opening) -> (Option<StoreError>, Opening) {
    match unsaved {
        None => (None, opening),
        Some(Unsaved::Change(error)) => (Some(error), opening),
        Some(Unsaved::Setting) => {
            let problem = setting_problem(opening.lang, opening.problem);
            (
                None,
                Opening {
                    problem: Some(problem),
                    ..opening
                },
            )
        }
    }
}

/// The start's problem text for a setting that couldn't be remembered, after any problem the start already has (both
/// are told, joined). Built once per run, as `start_problem` is.
fn setting_problem(lang: timtapper_i18n::Lang, earlier: Option<&'static str>) -> &'static str {
    static PROBLEM: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    PROBLEM
        .get_or_init(|| {
            let setting = lang.translate("Could not save this setting — it applies until the app restarts");
            match earlier {
                Some(earlier) => join_sentences(earlier, &setting),
                None => setting,
            }
        })
        .as_str()
}

/// The language, theme and mode the app opens in, and what went wrong before the UI ran.
fn opening_for(settings: &dyn SettingsStore) -> Opening {
    let (lang, theme, mode) = Appearance::remembered(settings, crate::lang::system().as_deref());
    Opening {
        lang,
        theme,
        mode,
        problem: start_problem(lang),
    }
}

/// What went wrong before the UI ran, in `lang`, kept for the run (the workspace shows it once).
fn start_problem(lang: timtapper_i18n::Lang) -> Option<&'static str> {
    // the workspace wants a `'static` text; it is built once per run, not once per mount of the app
    static PROBLEM: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    PROBLEM.get_or_init(|| problems_text(lang)).as_deref()
}

/// Every problem the start met, in `lang`, joined into one notice; none when there was none.
fn problems_text(lang: timtapper_i18n::Lang) -> Option<String> {
    let folder = data_folder_text(lang);
    let settings = settings_text(lang);
    match (folder, settings) {
        (Some(folder), Some(settings)) => Some(join_sentences(&folder, &settings)),
        (one, other) => one.or(other),
    }
}

/// The notice for a data folder that couldn't be moved, if that happened.
#[cfg(not(target_arch = "wasm32"))]
fn data_folder_text(lang: timtapper_i18n::Lang) -> Option<String> {
    let err = crate::data_folder::problem()?;
    Some(timtapper_i18n::fill(
        &lang.translate("Couldn't move your data to {to} ({reason}): using {from} until the next start"),
        &[
            ("to", &err.to.display().to_string()),
            ("reason", &err.reason),
            ("from", &err.from.display().to_string()),
        ],
    ))
}

/// The notice for a settings file that was moved aside (naming it) or can't be read, if that happened.
#[cfg(not(target_arch = "wasm32"))]
fn settings_text(lang: timtapper_i18n::Lang) -> Option<String> {
    match crate::settings::start_problem()? {
        crate::settings::SettingsProblem::Kept(file) => Some(timtapper_i18n::fill(
            &lang.translate(
                "Your settings file couldn't be read, so Timtapper started with the default settings. The unreadable file is kept as {file}.",
            ),
            &[("file", &file.display().to_string())],
        )),
        crate::settings::SettingsProblem::Unreadable => Some(lang.translate(
            "Timtapper couldn't read its settings file, so it started with the default settings. Close any other copy of Timtapper, then start it again.",
        )),
    }
}

/// The start's notices are none on the web: it has no data folder or settings file of its own to move.
#[cfg(target_arch = "wasm32")]
fn data_folder_text(_lang: timtapper_i18n::Lang) -> Option<String> {
    None
}

#[cfg(target_arch = "wasm32")]
fn settings_text(_lang: timtapper_i18n::Lang) -> Option<String> {
    None
}

/// The start screen's line for a database that won't open, in `lang`.
fn open_failed_text(lang: timtapper_i18n::Lang) -> String {
    timtapper_ui_shared::open_failed_sentence(&|english: &str| lang.translate(english))
}

/// A line on its own before the workspace runs (opening, or why the database can't be opened), in the theme and
/// mode the app opens in. What the person can do about it, if anything, goes under it.
#[component]
fn StartLine(opening: Opening, text: String, #[props(default)] children: Element) -> Element {
    let css = format!("{} {}", font_faces(), opening.theme.css(opening.mode));
    rsx! {
        // a plain link, not `document::Stylesheet`: Dioxus keeps one of those per file, and this one going away
        // with the line would take the workspace's own with it
        link { rel: "stylesheet", href: SHARED_CSS }
        style { {css} }
        // an update can still be offered when this copy can't open newer data
        UpdateBanner { fallback: opening.lang }
        main { class: "screen start-line", "data-testid": "start-line",
            p { class: "text", "{text}" }
            {children}
        }
    }
}

/// A prop that is the same app-wide handle on every render.
#[derive(Clone)]
struct Shared(SharedStore);

impl PartialEq for Shared {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

/// A prop that is the same settings on every render.
#[derive(Clone)]
struct Settings(Rc<dyn SettingsStore>);

impl PartialEq for Settings {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

#[component]
fn Ready(store: Shared, settings: Settings, opening: Opening, unsaved: Option<StoreError>) -> Element {
    let services = use_hook(|| {
        // the day rule: events dated before today that are still in progress are finished, once the store is open
        crate::day_rule::finish_past_events(&mut store.0.clone());
        // a broken list (a build mistake, caught by catalog's tests) means every portrait is looked up in the data
        // folder; the start already logged it as an error when installing the leaders
        let bundled = crate::catalog::bundled().map_or_else(
            |e| {
                tracing::error!(error = %e, "no bundled portraits");
                std::collections::BTreeSet::default()
            },
            |b| b.leaders.into_iter().map(|l| l.code).collect(),
        );
        Services {
            store: store.0.clone(),
            settings: Rc::clone(&settings.0),
            portraits: Rc::new(AppPortraits::new(bundled)),
            leader_updates: Rc::new(AppLeaderUpdates {
                settings: Rc::clone(&settings.0),
            }),
            cards: Rc::new(AppCards { store: store.0.clone() }),
            revision: Signal::new(0),
            stale_notice: NoticeOnce::default(),
            tab_stale: Signal::new(false),
        }
    });
    use_context_provider(|| services.clone());
    // the midnight watch of the day rule (native: the web checks the day when it opens)
    #[cfg(not(target_arch = "wasm32"))]
    use_hook(|| crate::day_rule::watch_midnight(services.clone()));
    // the Bandai TCG+ port: on the web there is none, so the TCG+ screens show nothing there
    #[cfg(not(target_arch = "wasm32"))]
    crate::tcg_plus::provide(&store.0, &settings.0);
    use_context_provider(app_facts);
    let background = use_context_provider(|| BackgroundChange {
        count: Signal::new(0_u64),
        not_kept: Signal::new(None),
    });
    use_hook(|| {
        #[cfg(feature = "test-driver")]
        crate::driver::after_load(&services.store, opening.lang);
        start_background(&services, background, unsaved.clone());
    });
    rsx! { Workspace { opening } }
}

/// Starts the background work once the workspace is up: the start's own unsaved install goes to the shell first, then
/// the daily leader check runs. What the shell must tell the person goes through `background` (see `hand_over`).
fn start_background(services: &Services, background: BackgroundChange, startup: Option<StoreError>) {
    let services = services.clone();
    spawn(async move {
        tracing::info!("ready");
        let startup = Background {
            changed: startup.is_some(),
            not_kept: startup,
        };
        hand_over(background, startup);
        let check = crate::catalog::check_in_background(services.store.clone(), Rc::clone(&services.settings)).await;
        if let Some(why) = &check.not_kept {
            services.met(why);
        }
        hand_over(background, check);
    });
}

/// Hands the shell a background change: the refusal first (the shell tells it once), then the count (the readers
/// redraw), when the change moved the catalogue.
fn hand_over(mut background: BackgroundChange, change: Background) {
    if let Some(why) = change.not_kept {
        background.not_kept.set(Some(why));
    }
    if change.changed {
        background.count += 1;
    }
}

/// The version and build Settings › About shows: the release target the updater goes by on Windows and Android, the
/// one compiled in on the web.
fn app_facts() -> AppFacts {
    #[cfg(not(target_arch = "wasm32"))]
    let target = timtapper_updater::target::release_target().map(|t| t.to_string());
    #[cfg(target_arch = "wasm32")]
    let target = option_env!("TIMTAPPER_RELEASE_TARGET").map(str::to_owned);
    AppFacts {
        version: crate::VERSION,
        build: Build::from_target(target),
    }
}
