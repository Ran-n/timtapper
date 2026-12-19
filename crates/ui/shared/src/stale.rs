/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/16 09:00:00.000000
+ Revised: 	2026/12/19 23:22:43.838329
*/

//! The stale banner: says that this tab stopped saving because another tab saved first, and stays while the tab is
//! stale (a toast fades after a few seconds, and every later save would be lost unseen). It sits in the top area with
//! the update banner. Only the web's tabs can go stale; its Reload button reloads the page, which is how the tab sees
//! the other tab's data.

use dioxus::prelude::*;
use timtapper_events::StoreError;

use crate::{store_error_sentence, use_appearance, use_services};

/// The banner while this tab is stale; nothing otherwise.
#[component]
pub fn StaleBanner() -> Element {
    let services = use_services();
    if !(services.tab_stale)() {
        return rsx! {};
    }
    let appearance = use_appearance();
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
    use dioxus::prelude::*;
    use timtapper_events::StoreError;

    use super::StaleBanner;
    use crate::{
        test_support::{Harness, Setup, render},
        use_services,
    };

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
