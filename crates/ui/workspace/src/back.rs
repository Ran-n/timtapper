/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 23:53:50.658228
+ Revised: 	2026/12/22 19:32:29.241769
*/

//! Android's back button (the Python app's (1.5.0) `ui/app.py`'s `view_pop`): the activity
//! (packaging/android/MainActivity.kt) asks the page through `window.timtapperBack()`, which answers at once. On a
//! screen above the tabs (an event) back returns to the screen before it; on a tab a first press says "Press
//! back again to exit" and a second within two seconds answers `exit`, which moves the app to the background. Other
//! platforms never call it (their back is the browser's or none). The same rule serves the Back arrows of those screens
//! (see [`back_to`]). An overlay that is open (the confirm dialog, the leader sheet, the event's ⋮ menu, the full-screen
//! logo) takes the
//! press first: it closes and back goes no further, as on Android.

use dioxus::prelude::*;
use timtapper_ui_shared::{
    Confirmer, Picker, Showcase, js_string, use_appearance, use_confirmer, use_notifier, use_picker, use_showcase,
};

use crate::routes::Route;

/// The elements of the overlays a Back press closes first: the confirm dialog, the leader sheet, the event's ⋮ menu and
/// the full-screen logo (ids in `ui/shared` and `ui/event`).
const OVERLAYS: &str = "#confirm-dialog, #leader-picker-sheet, #event-menu, #showcase";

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
    /// A screen above the tabs (an event), whose parent is the screen a page opened from its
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
    let screen = js_string(match from {
        BackFrom::Tab => "tab",
        BackFrom::Page { .. } => "page",
    });
    let overlays = js_string(OVERLAYS);
    format!(
        r"
window.timtapperBack = () => {{
    if (document.querySelector({overlays})) {{ dioxus.send('overlay'); return 'handled'; }}
    if ({screen} === 'page') {{ dioxus.send('back'); return 'handled'; }}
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
    let overlays = Overlays {
        confirmer: use_confirmer(),
        picker: use_picker(),
        showcase: use_showcase(),
        menu,
    };
    use_hook(move || {
        spawn(async move {
            let mut channel = document::eval(&bridge(&from));
            while let Ok(press) = channel.recv::<String>().await {
                match press.as_str() {
                    "back" => back_from_page(&from, trail),
                    "overlay" => {
                        close_overlays(overlays);
                    }
                    "hint" => notifier.info(appearance.tr("Press back again to exit")),
                    other => tracing::warn!(other, "back: unknown message from the page"),
                }
            }
        });
    });
    rsx! {}
}

/// What can be open over a screen: the confirm dialog, the leader sheet, the full-screen logo and the screen's ⋮ menu.
#[derive(Clone, Copy)]
pub struct Overlays {
    /// The confirm dialog.
    pub confirmer: Confirmer,
    /// The leader sheet.
    pub picker: Picker,
    /// The full-screen logo.
    pub showcase: Showcase,
    /// The screen's ⋮ menu, on the screens that have one.
    pub menu: Option<Signal<bool>>,
}

/// Closes what is open over the screen. The page asks only when one of them is on screen (see [`bridge`]), so nothing
/// here reports whether anything was open.
pub fn close_overlays(overlays: Overlays) {
    overlays.confirmer.close();
    overlays.picker.dismiss();
    overlays.showcase.close();
    if let Some(mut menu) = overlays.menu
        && let Ok(mut open) = menu.try_write()
    {
        *open = false;
    }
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
        Action, PickRequest, Question, SHOWCASE,
        test_support::{Harness, Setup},
        use_confirmer, use_picker, use_showcase,
    };

    use super::{BackFrom, OVERLAYS, Overlays, Route, Trail, bridge, close_overlays};
    use timtapper_ui_shared::js_string;

    fn events() -> Route {
        Route::Events {}
    }

    fn event(id: i64) -> Route {
        Route::Event { id }
    }

    thread_local! {
        /// The overlays the test's screen opened, handed to the test.
        static OPENED: RefCell<Option<Overlays>> = const { RefCell::new(None) };
    }

    /// A screen that opens a question, the leader sheet, the full-screen logo and its ⋮ menu as it first renders.
    #[component]
    fn Opened() -> Element {
        let (confirmer, picker, showcase) = (use_confirmer(), use_picker(), use_showcase());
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
                scope: None,
                on_pick: Action::new(|_| {}),
            });
            showcase.show();
            let overlays = Overlays {
                confirmer,
                picker,
                showcase,
                menu: Some(menu),
            };
            OPENED.with_borrow_mut(|opened| *opened = Some(overlays));
        });
        rsx! {}
    }

    fn opened_page(setup: Setup) -> Element {
        rsx! { Harness { setup, Opened {} } }
    }

    #[test]
    fn back_with_overlays_open_closes_them() {
        let mut dom = VirtualDom::new_with_props(opened_page, Setup::new());
        dom.rebuild_in_place();
        let overlays = OPENED.with_borrow(|opened| opened.expect("the screen opened them"));
        let any_open = |o: Overlays| {
            o.confirmer.asking().is_some()
                || o.picker.showing().is_some()
                || o.showcase.showing()
                || o.menu.is_some_and(|menu| *menu.peek())
        };
        assert!(
            dom.in_scope(ScopeId::ROOT, || all_open(overlays)),
            "the screen opened all four"
        );
        dom.in_scope(ScopeId::ROOT, || close_overlays(overlays));
        assert!(!dom.in_scope(ScopeId::ROOT, || any_open(overlays)));
        dom.in_scope(ScopeId::ROOT, || close_overlays(overlays));
        assert!(
            !dom.in_scope(ScopeId::ROOT, || any_open(overlays)),
            "a second press changes nothing"
        );
    }

    fn all_open(o: Overlays) -> bool {
        o.confirmer.asking().is_some()
            && o.picker.showing().is_some()
            && o.showcase.showing()
            && o.menu.is_some_and(|menu| *menu.peek())
    }

    #[test]
    fn back_looks_for_the_full_screen_logo() {
        assert!(OVERLAYS.contains(&format!("#{SHOWCASE}")), "{OVERLAYS}");
    }

    #[test]
    fn the_page_asks_the_app_before_it_navigates_or_hints() {
        for from in [BackFrom::Tab, BackFrom::Page { parent: events() }] {
            let script = bridge(&from);
            assert!(script.contains(&js_string(OVERLAYS)), "{script}");
            assert!(script.contains("dioxus.send('overlay')"), "{script}");
            let overlay_check = script.find(&js_string(OVERLAYS)).unwrap_or(usize::MAX);
            let first_branch = script.find("=== 'page'").unwrap_or(0);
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
