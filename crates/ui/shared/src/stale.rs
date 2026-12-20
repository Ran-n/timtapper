/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/16 09:00:00.000000
+ Revised: 	2026/12/20 00:35:19.394523
*/

//! The stale banner: says that this tab stopped saving because another tab saved first, and stays while the tab is
//! stale (a toast fades after a few seconds, and every later save would be lost unseen). It sits in the top area with
//! the update banner. Only the web's tabs can go stale; its Reload button reloads the page, which is how the tab sees
//! the other tab's data.

use dioxus::prelude::*;
use timtapper_events::StoreError;

use crate::{store_error_sentence, use_appearance, use_services};

/// How many stale banners are mounted. A banner on screen says what a refused save's toast would, so the toast is
/// left out while one is (`notice_due` in `save_notice.rs`).
static MOUNTED: GlobalSignal<usize> = GlobalSignal::new(|| 0);

/// Whether a stale banner is on screen, in the screen the caller is in.
#[must_use]
pub fn stale_banner_mounted() -> bool {
    *MOUNTED.peek() > 0
}

/// The banner while this tab is stale; nothing otherwise.
#[component]
pub fn StaleBanner() -> Element {
    let services = use_services();
    let appearance = use_appearance();
    use_hook(|| *MOUNTED.write() += 1);
    use_drop(|| *MOUNTED.write() -= 1);
    if !(services.tab_stale)() {
        return rsx! {};
    }
    let sentence = appearance.with_tr(|tr| store_error_sentence(&StoreError::Stale, tr));
    rsx! {
        div { class: "update-banner", role: "alert", "data-testid": "stale-banner",
            p { class: "text", "{sentence}" }
            if cfg!(target_arch = "wasm32") {
                div { class: "buttons",
                    button { class: "filled-button", "data-testid": "stale-reload",
                        onclick: move |_| {
                            document::eval("window.location.reload()");
                        },
                        {appearance.tr("Reload")}
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, rc::Rc};

    use dioxus::prelude::*;
    use timtapper_events::StoreError;

    use super::StaleBanner;
    use crate::{
        test_support::{Harness, Setup, render},
        use_services,
    };

    /// Hands the test the tab's stale flag from the services a component sees.
    #[derive(Clone, Default)]
    struct Capture(Rc<RefCell<Option<Signal<bool>>>>);

    impl PartialEq for Capture {
        fn eq(&self, _: &Self) -> bool {
            true
        }
    }

    #[component]
    fn Taker(capture: Capture) -> Element {
        let services = use_services();
        use_hook(|| *capture.0.borrow_mut() = Some(services.tab_stale));
        rsx! { StaleBanner {} }
    }

    #[component]
    fn Host(capture: Capture) -> Element {
        rsx! { Harness { setup: Setup::new(), Taker { capture } } }
    }

    #[test]
    fn a_tab_that_turns_stale_while_shown_gets_its_banner_on_the_next_render() {
        let capture = Capture::default();
        let mut dom = VirtualDom::new_with_props(
            Host,
            HostProps {
                capture: capture.clone(),
            },
        );
        dom.rebuild_in_place();
        let mut stale = capture.0.borrow().expect("the banner's component took the flag");
        dom.in_scope(ScopeId::ROOT, || stale.set(true));
        dom.process_events();
        let _ = dom.render_immediate_to_vec();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains("data-testid=\"stale-banner\""), "{html}");
    }

    /// A screen whose tab has just met a refused save, as a write does.
    #[component]
    fn MetStale() -> Element {
        let services = use_services();
        use_hook(move || services.met(&StoreError::Stale));
        rsx! { StaleBanner {} }
    }

    #[test]
    fn a_tab_that_stopped_saving_keeps_its_banner() {
        let html = render(|| rsx! { Harness { setup: Setup::new(), MetStale {} } });
        assert!(html.contains("data-testid=\"stale-banner\""), "{html}");
        assert!(html.contains("Your data changed in another tab"), "{html}");
        assert!(html.contains("role=\"alert\""), "{html}");
    }

    #[test]
    fn a_tab_still_saving_shows_no_banner() {
        let html = render(|| rsx! { Harness { setup: Setup::new(), StaleBanner {} } });
        assert!(!html.contains("stale-banner"), "{html}");
    }
}
