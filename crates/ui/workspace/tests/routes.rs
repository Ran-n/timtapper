/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:47.092932
+ Revised: 	2026/12/22 19:32:30.103396
*/

//! Routing (the Python app's (1.5.0) `ui/app.py`): each route opens its screen in the shell, `/` reopens the last tab,
//! an unknown path or a missing event falls back to the list, and showing a tab remembers it.

use std::{cell::RefCell, rc::Rc, sync::Arc};

use dioxus::{
    history::{History, MemoryHistory},
    prelude::*,
};
use timtapper_events::{EventStore, EventType, NewEvent};
use timtapper_ui_shared::{
    Action, Confirmer, PickRequest, Picker, Question, SettingsStore,
    test_support::{Harness, Setup, render_with},
    use_confirmer, use_picker,
};
use timtapper_ui_workspace::{Route, Trail};

/// A browser's history for the router. A push or a replace tells the router's subscribers, as the app's navigator
/// does; a Back or Forward (`pop`) does the same without the router's own callbacks running, as a browser's popstate
/// does.
struct Browser {
    memory: MemoryHistory,
    told: RefCell<Option<Arc<dyn Fn() + Send + Sync>>>,
}

impl Browser {
    fn at(path: &str) -> Self {
        Self {
            memory: MemoryHistory::with_initial_path(path),
            told: RefCell::new(None),
        }
    }

    fn tell(&self) {
        let told = self.told.borrow().clone();
        if let Some(told) = told {
            told();
        }
    }

    /// Back, as the browser's button does it.
    fn pop(&self) {
        self.memory.go_back();
        self.tell();
    }
}

impl History for Browser {
    fn current_route(&self) -> String {
        self.memory.current_route()
    }

    fn can_go_back(&self) -> bool {
        self.memory.can_go_back()
    }

    fn go_back(&self) {
        self.memory.go_back();
    }

    fn can_go_forward(&self) -> bool {
        self.memory.can_go_forward()
    }

    fn go_forward(&self) {
        self.memory.go_forward();
    }

    fn push(&self, route: String) {
        self.memory.push(route);
        self.tell();
    }

    fn replace(&self, path: String) {
        self.memory.replace(path);
        self.tell();
    }

    fn updater(&self, callback: Arc<dyn Fn() + Send + Sync>) {
        *self.told.borrow_mut() = Some(callback);
    }
}

/// What a test holds on to: the browser the router runs on, and the Back trail as the screen last left it.
#[derive(Clone)]
struct Session {
    browser: Rc<Browser>,
    trail: Rc<RefCell<Trail>>,
    overlays: Rc<RefCell<Option<(Confirmer, Picker)>>>,
}

impl Session {
    /// A fresh session whose browser opens at `path`.
    fn at(path: &str) -> Self {
        Self {
            browser: Rc::new(Browser::at(path)),
            trail: Rc::new(RefCell::new(Trail::default())),
            overlays: Rc::new(RefCell::new(None)),
        }
    }

    /// The confirm dialog and the leader sheet of the running app (set once it has rendered).
    fn overlays(&self) -> (Confirmer, Picker) {
        self.overlays.borrow().expect("the app rendered its overlays")
    }
}

impl PartialEq for Session {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.browser, &other.browser)
    }
}

#[derive(Clone, PartialEq)]
struct At {
    setup: Setup,
    path: String,
}

#[component]
fn RoutedIn(session: Session) -> Element {
    use_context_provider(|| Signal::new(Trail::default()));
    let browser: Rc<dyn History> = session.browser.clone();
    use_hook(|| dioxus::history::provide_history_context(browser));
    let trail = use_context::<Signal<Trail>>();
    let kept = session.trail.clone();
    use_effect(move || *kept.borrow_mut() = trail.read().clone());
    let (confirmer, picker) = (use_confirmer(), use_picker());
    let overlays = session.overlays.clone();
    use_hook(move || *overlays.borrow_mut() = Some((confirmer, picker)));
    rsx! { Router::<Route> {} }
}

#[component]
fn RoutedAt(path: String) -> Element {
    let session = use_hook(|| Session::at(&path));
    rsx! { RoutedIn { session } }
}

fn page(setup: Setup, path: &str) -> String {
    render_with(
        |at: At| rsx! { Harness { setup: at.setup, RoutedAt { path: at.path } } },
        At {
            setup,
            path: path.into(),
        },
    )
}

#[test]
fn each_tab_opens_with_its_title_and_the_bar_marking_it() {
    for (path, title, tab) in [
        ("/events", "Events", "events"),
        ("/stats", "Stats", "stats"),
        ("/settings", "Settings", "settings"),
    ] {
        let html = page(Setup::new(), path);
        assert!(html.contains(&format!("<h1>{title}</h1>")), "{path}: {html}");
        assert!(
            html.contains(&format!("aria-current=\"page\" data-testid=\"nav-{tab}\"")),
            "{path}: {html}"
        );
    }
}

#[test]
fn only_the_events_tab_carries_the_logo() {
    assert!(page(Setup::new(), "/events").contains("data-testid=\"logo\""));
    assert!(!page(Setup::new(), "/stats").contains("data-testid=\"logo\""));
}

#[test]
fn showing_a_tab_remembers_it_and_the_start_reopens_it() {
    let setup = Setup::new();
    let _ = page(setup.clone(), "/settings");
    assert_eq!(setup.settings.get(timtapper_prefs::TAB).as_deref(), Some("settings"));
    let html = page(setup, "/");
    assert!(html.contains("<h1>Settings</h1>"), "{html}");
}

#[test]
fn a_first_start_opens_the_events() {
    assert!(page(Setup::new(), "/").contains("<h1>Events</h1>"));
}

#[test]
fn an_unknown_path_shows_the_events() {
    assert!(page(Setup::new(), "/nowhere/at/all").contains("<h1>Events</h1>"));
}

#[test]
fn an_event_opens_above_the_list_with_a_way_back_and_no_tab_bar() {
    let setup = Setup::new();
    let mut store = setup.store.clone();
    let event = store
        .create_event(&NewEvent {
            name: "Sunday locals".into(),
            event_type: EventType::from_key("locals").expect("a type"),
            date: "2026-12-05".into(),
            leader: None,
        })
        .expect("created");
    let html = page(setup, &format!("/event/{}", event.id));
    assert!(
        html.contains("<h1>Event</h1>") && html.contains("data-testid=\"back\""),
        "{html}"
    );
    assert!(!html.contains("data-testid=\"nav\""));
}

#[test]
fn a_missing_event_says_so_and_shows_the_list() {
    let html = page(Setup::new(), "/event/999");
    assert!(html.contains("That event no longer exists"), "{html}");
    assert!(html.contains("<h1>Events</h1>"), "{html}");
}

#[test]
fn screens_open_events_by_the_routes_own_path() {
    assert_eq!(Route::Event { id: 42 }.to_string(), timtapper_ui_shared::event_path(42));
}

#[derive(Clone, PartialEq)]
struct DraftAt {
    setup: Setup,
    draft: timtapper_events::Event,
}

#[component]
fn WithDraft(draft: timtapper_events::Event) -> Element {
    let made = timtapper_ui_shared::use_draft();
    use_hook(move || made.made(draft));
    rsx! { RoutedAt { path: "/events" } }
}

#[test]
fn an_untouched_new_event_is_dropped_on_leaving_it_and_a_changed_one_kept() {
    for (rename, kept) in [(false, false), (true, true)] {
        let setup = Setup::new();
        let mut store = setup.store.clone();
        let draft =
            timtapper_ui_events::create_new_event(&mut store, "2026-12-05", &|s: &str| s.to_owned()).expect("made");
        if rename {
            let change = timtapper_events::EventChange {
                name: Some("Renamed".into()),
                ..Default::default()
            };
            store.update_event(draft.id, &change).expect("renamed");
        }
        let id = draft.id;
        let _ = render_with(
            |d: DraftAt| rsx! { Harness { setup: d.setup, WithDraft { draft: d.draft } } },
            DraftAt {
                setup: setup.clone(),
                draft,
            },
        );
        assert_eq!(setup.store.event(id).is_ok(), kept, "renamed: {rename}");
    }
}

#[test]
fn a_missing_event_shows_the_events_with_its_notice() {
    let html = page(Setup::new(), "/event/999");
    assert!(html.contains("<h1>Events</h1>"), "{html}");
    assert!(html.contains("That event no longer exists"), "{html}");
}

/// Renders a fresh app on `session`'s browser, then lets what it queued run, as a page's first draw does.
fn hosted(session: Session) -> VirtualDom {
    let mut dom = VirtualDom::new_with_props(hosted_app, session);
    dom.rebuild_in_place();
    settle(&mut dom);
    dom
}

/// The app's shell around the router, on `session`'s browser.
fn hosted_app(session: Session) -> Element {
    rsx! { Harness { setup: Setup::new(), RoutedIn { session } } }
}

/// Lets the effects and the redraws a change queued run, a few passes over.
fn settle(dom: &mut VirtualDom) {
    for _ in 0..4 {
        dom.process_events();
        let _ = dom.render_immediate_to_vec();
    }
}

/// The Back trail after showing `routes` in order.
fn trail_of(routes: &[Route]) -> Trail {
    let mut trail = Trail::default();
    for route in routes {
        trail.visit(route);
    }
    trail
}

#[test]
fn a_direct_load_is_the_first_screen_of_the_back_trail() {
    let session = Session::at("/events");
    let _dom = hosted(session.clone());
    assert_eq!(*session.trail.borrow(), trail_of(&[Route::Events {}]));
}

#[test]
fn a_push_from_the_app_is_recorded_above_the_screen_it_came_from() {
    let session = Session::at("/events");
    let mut dom = hosted(session.clone());
    session.browser.push("/event/5".into());
    settle(&mut dom);
    assert_eq!(
        *session.trail.borrow(),
        trail_of(&[Route::Events {}, Route::Event { id: 5 }])
    );
    assert!(session.trail.borrow().can_go_back());
}

#[test]
fn a_browser_back_is_recorded_though_the_router_was_not_asked_to_go_back() {
    let session = Session::at("/events");
    let mut dom = hosted(session.clone());
    session.browser.push("/event/5".into());
    settle(&mut dom);
    session.browser.pop();
    settle(&mut dom);
    assert_eq!(*session.trail.borrow(), trail_of(&[Route::Events {}]));
    assert!(!session.trail.borrow().can_go_back());
}

#[test]
fn leaving_a_screen_closes_its_open_question_and_its_sheet() {
    let session = Session::at("/events");
    let mut dom = hosted(session.clone());
    session.browser.push("/settings".into());
    settle(&mut dom);
    let (confirmer, picker) = session.overlays();
    dom.in_scope(ScopeId::ROOT, || {
        confirmer.ask(Question {
            title: "Delete this event?".into(),
            body: String::new(),
            confirm: "Delete".into(),
            cancel: "Cancel".into(),
            on_yes: Action::new(|()| {}),
        });
        picker.open(PickRequest {
            title: "Opponent's leader".into(),
            scope: None,
            on_pick: Action::new(|_| {}),
        });
    });
    settle(&mut dom);
    assert_eq!(
        dom.in_scope(ScopeId::ROOT, || confirmer.asking()).as_deref(),
        Some("Delete this event?")
    );
    session.browser.pop();
    settle(&mut dom);
    assert_eq!(
        dom.in_scope(ScopeId::ROOT, || confirmer.asking()),
        None,
        "the question stayed open"
    );
    assert_eq!(
        dom.in_scope(ScopeId::ROOT, || picker.showing()),
        None,
        "the sheet stayed open"
    );
}

#[test]
fn without_a_tcg_plus_port_there_is_no_tcg_plus_entry_or_screen() {
    // the web build provides no port: the entry and the "From TCG+" screen both show nothing
    let html = page(Setup::new(), "/events");
    assert!(!html.contains("data-testid=\"tcg-plus-entry\""), "{html}");
    let screen = page(Setup::new(), "/tcg-plus");
    assert!(!screen.contains("From TCG+"), "{screen}");
    assert!(!screen.contains("data-testid=\"tcg-plus-screen\""), "{screen}");
}
