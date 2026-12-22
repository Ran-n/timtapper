/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:46.014930
+ Revised: 	2026/12/23 00:18:01.891007
*/

//! Stand-ins for the services the app wires (feature `test-support`, for the UI crates' tests only): a real SQLite
//! database in memory, settings in a map, no pictures, a leader update and a card painter that answer what the test
//! says. [`Harness`] provides them and the shell's contexts around the component under test, so it renders with
//! dioxus-ssr exactly as in the app.

use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    rc::Rc,
};

use dioxus::prelude::*;
use timtapper_events::Event;
use timtapper_i18n::Lang;
use timtapper_storage::{SharedStore, SqliteStore};

mod failing;

pub use failing::{Unreadable, logged, redraw_after_write};

use crate::{
    AppFacts, AppTheme, Appearance, Build, CardPainter, ConfirmDialog, Confirmer, Draft, LeaderPickerSheet,
    LeaderUpdateError, LeaderUpdates, LeadersUpdated, LocalFuture, Mode, NoticeOnce, Notices, Notifier, Picker,
    Portraits, Services, SettingsStore, Showcase, ShowcaseView, get_theme,
};

/// Settings kept in a map; `refuse` makes every save fail, as a full disk would.
#[derive(Default)]
pub struct MemorySettings {
    values: RefCell<BTreeMap<String, String>>,
    /// Whether saving fails.
    pub refuse: Cell<bool>,
    /// How many saves were kept: a test can prove an unchanged value was not written again.
    pub writes: Cell<u32>,
}

impl SettingsStore for MemorySettings {
    fn get(&self, key: &str) -> Option<String> {
        self.values.borrow().get(key).cloned()
    }

    fn set(&self, key: &str, value: &str) -> Result<(), String> {
        if self.refuse.get() {
            return Err("disk full".into());
        }
        self.writes.set(self.writes.get() + 1);
        self.values.borrow_mut().insert(key.into(), value.into());
        Ok(())
    }
}

/// No leader has a picture.
pub struct NoPortraits;

impl Portraits for NoPortraits {
    fn src(&self, _code: &str) -> Option<String> {
        None
    }
}

/// A leader update that answers `outcome` at once.
pub struct FixedUpdate(pub Result<LeadersUpdated, LeaderUpdateError>);

impl LeaderUpdates for FixedUpdate {
    fn run(&self, _store: SharedStore) -> LocalFuture<Result<LeadersUpdated, LeaderUpdateError>> {
        let outcome = self.0.clone();
        Box::pin(async move { outcome })
    }
}

/// A card painter that draws a few fixed bytes.
pub struct FixedCards;

impl CardPainter for FixedCards {
    fn event_card(&self, _event: Event, _lang: Lang) -> LocalFuture<Result<Vec<u8>, String>> {
        Box::pin(async { Ok(b"png".to_vec()) })
    }

    fn stats_card(&self, _request: crate::StatsCardRequest) -> LocalFuture<Result<Vec<u8>, String>> {
        Box::pin(async { Ok(b"png".to_vec()) })
    }
}

/// What a test's app starts with.
#[derive(Clone)]
pub struct Setup {
    /// The database (in memory).
    pub store: SharedStore,
    /// The settings.
    pub settings: Rc<MemorySettings>,
    /// What "Update leaders" answers.
    pub update: Result<LeadersUpdated, LeaderUpdateError>,
    /// The language.
    pub lang: Lang,
    /// The theme.
    pub theme: &'static AppTheme,
    /// The mode.
    pub mode: Mode,
    /// The version and build About shows.
    pub facts: AppFacts,
}

impl Setup {
    /// An empty database, English, the default theme in System mode, and an update that adds nothing.
    ///
    /// # Panics
    /// When SQLite can't create a database in memory.
    #[must_use]
    pub fn new() -> Self {
        Self {
            store: SharedStore::new(SqliteStore::create_in_memory().expect("an in-memory database")),
            settings: Rc::new(MemorySettings::default()),
            update: Ok(LeadersUpdated {
                added: 0,
                updated: 0,
                failed_portraits: 0,
            }),
            lang: Lang::En,
            theme: get_theme(None),
            mode: Mode::System,
            facts: AppFacts {
                version: "1.2.3",
                build: Build::Source,
            },
        }
    }

    /// The same setup speaking `lang`.
    #[must_use]
    pub fn speaking(mut self, lang: Lang) -> Self {
        self.lang = lang;
        self
    }
}

impl Default for Setup {
    fn default() -> Self {
        Self::new()
    }
}

impl PartialEq for Setup {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.settings, &other.settings)
    }
}

/// Provides every context the app does, then renders `children` with the notices and the confirm dialog.
#[component]
pub fn Harness(setup: Setup, children: Element) -> Element {
    use_context_provider(|| Services {
        store: setup.store.clone(),
        settings: setup.settings.clone(),
        portraits: Rc::new(NoPortraits),
        leader_updates: Rc::new(FixedUpdate(setup.update.clone())),
        cards: Rc::new(FixedCards),
        revision: Signal::new(0),
        stale_notice: NoticeOnce::default(),
        tab_stale: Signal::new(false),
    });
    use_context_provider(|| Appearance {
        lang: Signal::new(setup.lang),
        theme: Signal::new(setup.theme),
        mode: Signal::new(setup.mode),
    });
    use_context_provider(|| setup.facts.clone());
    use_context_provider(Notifier::new);
    use_context_provider(Confirmer::new);
    use_context_provider(Draft::new);
    use_context_provider(Picker::new);
    use_context_provider(Showcase::new);
    crate::provide_leaders();
    rsx! {
        {children}
        Notices {}
        ConfirmDialog {}
        LeaderPickerSheet {}
        ShowcaseView {}
    }
}

/// `app` rendered to HTML once it settles (effects run, navigations done).
#[must_use]
pub fn render(app: fn() -> Element) -> String {
    settle(VirtualDom::new(app))
}

/// `app` with `props` rendered to HTML once it settles (effects run, navigations done).
#[must_use]
pub fn render_with<P: Clone + 'static>(app: fn(P) -> Element, props: P) -> String {
    settle(VirtualDom::new_with_props(app, props))
}

/// Renders `dom`, then lets what the first render queued (effects, redirects, signal writes) run and redraw.
fn settle(mut dom: VirtualDom) -> String {
    const PASSES: usize = 4;
    dom.rebuild_in_place();
    for _ in 0..PASSES {
        dom.process_events();
        let _ = dom.render_immediate_to_vec();
    }
    dioxus_ssr::render(&dom)
}

/// Whether the dropdown option `testid` (`<dropdown>-option-<value>`) is the chosen one in `html`: its tag carries
/// `aria-selected="true"`.
#[must_use]
pub fn chosen_option(html: &str, testid: &str) -> bool {
    html.split(&format!("data-testid=\"{testid}\""))
        .nth(1)
        .and_then(|rest| rest.split('>').next())
        .is_some_and(|tag| tag.contains("aria-selected=\"true\""))
}
