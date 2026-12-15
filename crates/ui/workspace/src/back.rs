/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 23:53:50.658228
+ Revised: 	2026/12/15 11:20:58.963852
*/

//! Android's back button (`ui/app.py`'s `view_pop`): the activity (packaging/android/MainActivity.kt) asks the page
//! through `window.timtapperBack()`, which answers at once. On a screen above the tabs (an event, Credits) back
//! returns to the screen before it; on a tab a first press says "Press back again to exit" and a second within two
//! seconds answers `exit`, which moves the app to the background. Other platforms never call it (their back is the
//! browser's or none). The same rule serves the Back arrows of those screens (see [`back_to`]).

use dioxus::prelude::*;
use timtapper_ui_shared::{use_appearance, use_notifier};

use crate::routes::Route;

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

/// Answers back on the screen it sits on; renders nothing.
#[component]
pub fn BackHandler(from: BackFrom) -> Element {
    let notifier = use_notifier();
    let appearance = use_appearance();
    let trail = use_context::<Signal<Trail>>();
    use_hook(move || {
        spawn(async move {
            let mut channel = document::eval(&bridge(&from));
            while let Ok(press) = channel.recv::<String>().await {
                match press.as_str() {
                    "back" => back_from_page(&from, trail),
                    "hint" => notifier.info(appearance.tr("Press back again to exit")),
                    other => tracing::warn!(other, "back: unknown message from the page"),
                }
            }
        });
    });
    rsx! {}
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
    use super::{Route, Trail};

    fn events() -> Route {
        Route::Events {}
    }

    fn event(id: i64) -> Route {
        Route::Event { id }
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
