/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 23:53:50.658228
+ Revised: 	2026/12/23 05:53:53.953525
*/

//! Android's back button (the Python app's (1.5.0) `ui/app.py`'s `view_pop`): the activity
//! (packaging/android/MainActivity.kt) asks the page through `window.timtapperBack()`, which answers at once. On a
//! screen above the tabs (an event) back returns to the screen before it; on a tab a first press says "Press
//! back again to exit" and a second within two seconds answers `exit`, which moves the app to the background. Other
//! platforms never call it (their back is the browser's or none). The same rule serves the Back arrows of those screens
//! (see [`back_to`]). An overlay that is open (the confirm dialog, the leader sheet, the event's ⋮ menu, the full-screen
//! logo) takes the
//! press first: it closes and back goes no further, as on Android.

use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;
use timtapper_ui_shared::{
    Confirmer, Picker, Showcase, use_appearance, use_confirmer, use_notifier, use_picker, use_showcase,
};

use crate::routes::Route;

mod script;
mod trail;

use script::{bridge, unbridge};
pub use trail::Trail;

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

/// Handlers numbered as they mount, so a page's bridge is removed only by the handler that installed it.
static NEXT_HANDLER: AtomicU64 = AtomicU64::new(1);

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
    let id = use_hook(|| NEXT_HANDLER.fetch_add(1, Ordering::Relaxed));
    use_hook(move || {
        spawn(async move {
            let mut channel = document::eval(&bridge(&from, id));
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
    use_drop(move || {
        document::eval(&unbridge(id));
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
        Action, PickRequest, Question,
        test_support::{Harness, Setup},
        use_confirmer, use_picker, use_showcase,
    };

    use super::{Overlays, close_overlays};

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
}
