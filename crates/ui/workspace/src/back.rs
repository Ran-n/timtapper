/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 23:53:50.658228
+ Revised: 	2026/12/15 15:01:57.521290
*/

//! Android's back button (the Python app's (1.5.0) `ui/app.py`'s `view_pop`): the activity
//! (packaging/android/MainActivity.kt) asks the page through `window.timtapperBack()`, which answers at once. On a
//! screen above the tabs (an event, Credits) back returns to the screen before it; on a tab a first press says "Press
//! back again to exit" and a second within two seconds answers `exit`, which moves the app to the background. Other
//! platforms never call it (their back is the browser's or none). The same rule serves the Back arrows of those screens
//! (see [`back_to`]). An overlay that is open (the confirm dialog, the leader sheet, the event's ⋮ menu) takes the
//! press first: it closes and back goes no further, as on Android.

use dioxus::prelude::*;
use timtapper_ui_shared::{Confirmer, Picker, use_appearance, use_confirmer, use_notifier, use_picker};

use crate::routes::Route;

/// The elements of the overlays a Back press closes first: the confirm dialog, the leader sheet and the event's ⋮ menu
/// (ids in `ui/shared` and `ui/event`).
const OVERLAYS: &str = "#confirm-dialog, #leader-picker-sheet, #event-menu";

/// The routes shown in this session, oldest first; the last is the screen on top.
///
/// The web's history can't tell whether the entry before the current one belongs to the app (a page opened from its
/// address has none), so the app keeps its own record. A replace is recorded as a new entry; the screens above the
/// tabs are only ever reached by a push or a load, so the answer stays right for them.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Trail(Vec<Route>);

impl Trail {
    /// Records that `route` is on screen: going back (the entry below it) drops the top, anything else adds one.
    pub fn visit(&mut self, route: &Route) {
        if self.0.last() == Some(route) {
            return;
        }
        let below = self.0.len().checked_sub(2).and_then(|at| self.0.get(at));
        if below == Some(route) {
            self.0.pop();
        } else {
            self.0.push(route.clone());
        }
    }

    /// Whether a screen was shown before the current one, so that going back stays inside the app.
    #[must_use]
    pub fn can_go_back(&self) -> bool {
        self.0.len() >= 2
    }
}

/// The screen back is pressed on.
#[derive(Debug, Clone, PartialEq)]
pub enum BackFrom {
    /// One of the tabs: the app's first screen.
    Tab,
    /// A screen above the tabs (an event, or the Credits page), whose parent is the screen a page opened from its
    /// address goes back to.
    Page {
        /// The screen that is one level up.
        parent: Route,
    },
}

/// How long a first press on a tab waits for the second, in milliseconds (as the Python app's timer).
const EXIT_WINDOW_MS: u32 = 2000;

/// The page's half: answers the activity synchronously, tells Rust what to show or where to go.
fn bridge(from: &BackFrom) -> String {
    let screen = match from {
        BackFrom::Tab => "tab",
        BackFrom::Page { .. } => "page",
    };
    format!(
        r"
window.timtapperBack = () => {{
    if (document.querySelector('{OVERLAYS}')) {{ dioxus.send('overlay'); return 'handled'; }}
    if ('{screen}' === 'page') {{ dioxus.send('back'); return 'handled'; }}
    const now = Date.now();
    if (now - (window.timtapperLastBack || 0) < {EXIT_WINDOW_MS}) {{ window.timtapperLastBack = 0; return 'exit'; }}
    window.timtapperLastBack = now;
    dioxus.send('hint');
    return 'handled';
}};
await new Promise(() => {{}});
"
    )
}

/// Answers back on the screen it sits on; renders nothing. `menu` is the screen's ⋮ menu, which a press closes too.
#[component]
pub fn BackHandler(from: BackFrom, #[props(default)] menu: Option<Signal<bool>>) -> Element {
    let notifier = use_notifier();
    let appearance = use_appearance();
    let trail = use_context::<Signal<Trail>>();
    let (confirmer, picker) = (use_confirmer(), use_picker());
    use_hook(move || {
        spawn(async move {
            let mut channel = document::eval(&bridge(&from));
            while let Ok(press) = channel.recv::<String>().await {
                match press.as_str() {
                    "back" => back_from_page(&from, trail),
                    "overlay" => {
                        close_overlays(confirmer, picker, menu);
                    }
                    "hint" => notifier.info(appearance.tr("Press back again to exit")),
                    other => tracing::warn!(other, "back: unknown message from the page"),
                }
            }
        });
    });
    rsx! {}
}

/// Closes what is open over the screen: the confirm dialog, the leader sheet and the ⋮ menu. Whether anything was open.
pub fn close_overlays(confirmer: Confirmer, picker: Picker, menu: Option<Signal<bool>>) -> bool {
    let menu_open = menu.is_some_and(|menu| menu.try_peek().is_ok_and(|open| *open));
    let was_open = confirmer.is_open() || picker.is_open() || menu_open;
    confirmer.close();
    picker.dismiss();
    if let Some(mut menu) = menu
        && let Ok(mut open) = menu.try_write()
    {
        *open = false;
    }
    was_open
}

/// Back from a page above the tabs; a tab never sends it, so one that does is logged.
fn back_from_page(from: &BackFrom, trail: Signal<Trail>) {
    match from {
        BackFrom::Page { parent } => back_to(trail, parent.clone()),
        BackFrom::Tab => tracing::warn!("back: a tab asked to go back from a page"),
    }
}

/// Goes back from a screen above the tabs: to the screen before it when the app showed one this session, else to
/// `parent`, the screen one level up (a page opened from its address has no screen before it to go back to).
pub fn back_to(trail: Signal<Trail>, parent: Route) {
    let navigator = navigator();
    if trail.peek().can_go_back() {
        navigator.go_back();
    } else {
        navigator.replace(parent);
    }
}

/// The handler a page's Back arrow calls: [`back_to`] for `parent`.
#[must_use]
pub fn back_arrow(trail: Signal<Trail>, parent: Route) -> Callback<()> {
    Callback::new(move |()| back_to(trail, parent.clone()))
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use dioxus::prelude::*;
    use timtapper_ui_shared::{
        Action, Confirmer, PickRequest, Picker, Question,
        test_support::{Harness, Setup},
        use_confirmer, use_picker,
    };

    use super::{BackFrom, Route, Trail, bridge, close_overlays};

    fn events() -> Route {
        Route::Events {}
    }

    fn event(id: i64) -> Route {
        Route::Event { id }
    }

    thread_local! {
        /// The overlays the test's screen opened, handed to the test.
        static OPENED: RefCell<Option<(Confirmer, Picker, Signal<bool>)>> = const { RefCell::new(None) };
    }

    /// A screen that opens a question, the leader sheet and its ⋮ menu as it first renders.
    #[component]
    fn Opened() -> Element {
        let (confirmer, picker) = (use_confirmer(), use_picker());
        let menu = use_signal(|| true);
        use_hook(move || {
            confirmer.ask(Question {
                title: "Delete this event?".into(),
                body: String::new(),
                confirm: "Delete".into(),
                cancel: "Cancel".into(),
                on_yes: Action::new(|()| {}),
            });
            picker.open(PickRequest {
                title: "Your leader".into(),
                on_pick: Action::new(|_| {}),
            });
            OPENED.with_borrow_mut(|opened| *opened = Some((confirmer, picker, menu)));
        });
        rsx! {}
    }

    fn opened_page(setup: Setup) -> Element {
        rsx! { Harness { setup, Opened {} } }
    }

    #[test]
    fn back_with_overlays_open_closes_them_and_reports_it_once() {
        let mut dom = VirtualDom::new_with_props(opened_page, Setup::new());
        dom.rebuild_in_place();
        let (confirmer, picker, menu) = OPENED.with_borrow(|opened| opened.expect("the screen opened them"));
        let first = dom.in_scope(ScopeId::ROOT, || close_overlays(confirmer, picker, Some(menu)));
        assert!(first, "the open overlays were closed by the press");
        assert!(!dom.in_scope(ScopeId::ROOT, || confirmer.is_open() || picker.is_open()));
        assert!(!dom.in_scope(ScopeId::ROOT, || *menu.peek()), "the ⋮ menu closed too");
        let second = dom.in_scope(ScopeId::ROOT, || close_overlays(confirmer, picker, Some(menu)));
        assert!(!second, "with nothing open, the press is left for the screen");
    }

    #[test]
    fn the_page_asks_the_app_before_it_navigates_or_hints() {
        for from in [BackFrom::Tab, BackFrom::Page { parent: events() }] {
            let script = bridge(&from);
            assert!(script.contains("#confirm-dialog") && script.contains("#leader-picker-sheet"));
            assert!(script.contains("#event-menu"), "{script}");
            assert!(script.contains("dioxus.send('overlay')"), "{script}");
            let overlay_check = script.find("#confirm-dialog").unwrap_or(usize::MAX);
            let first_branch = script.find("if ('").unwrap_or(0);
            assert!(overlay_check < first_branch, "the overlay check comes first: {script}");
        }
    }

    #[test]
    fn a_page_opened_from_its_address_has_no_screen_before_it() {
        let mut trail = Trail::default();
        trail.visit(&event(5));
        assert!(!trail.can_go_back());
    }

    #[test]
    fn a_push_from_a_tab_leaves_a_screen_to_go_back_to() {
        let mut trail = Trail::default();
        trail.visit(&events());
        trail.visit(&event(5));
        assert!(trail.can_go_back());
    }

    #[test]
    fn going_back_pops_the_screen_it_leaves() {
        let mut trail = Trail::default();
        trail.visit(&events());
        trail.visit(&event(5));
        trail.visit(&events());
        assert!(!trail.can_go_back());
        trail.visit(&event(6));
        assert!(trail.can_go_back());
    }

    #[test]
    fn a_repeated_route_is_not_recorded_twice() {
        let mut trail = Trail::default();
        trail.visit(&events());
        trail.visit(&events());
        assert!(!trail.can_go_back());
    }
}
