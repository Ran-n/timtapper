/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 20:12:00.000000
+ Revised: 	2026/12/15 20:24:18.344594
*/

//! A screen's top bar behind a back button: the back arrow, the screen's title, and whatever controls the screen puts
//! after the title.

use dioxus::prelude::*;

use crate::{IconView, icons, use_appearance};

/// The top bar of a screen opened from another: `title` (already translated) and `children` after it, on the right.
#[component]
pub fn BackBar(title: String, on_back: Callback<()>, children: Element) -> Element {
    let appearance = use_appearance();
    rsx! {
        header { class: "top-bar",
            button { class: "icon-button", "aria-label": appearance.tr("Back"), "data-testid": "back", onclick: move |_| on_back.call(()),
                IconView { icon: icons::ARROW_BACK }
            }
            h1 { "{title}" }
            {children}
        }
    }
}

#[cfg(test)]
mod tests {
    use dioxus::prelude::*;

    use super::BackBar;
    use crate::test_support::{Harness, Setup, render};

    #[test]
    fn the_back_bar_has_a_named_back_button_and_the_title() {
        let html = render(|| {
            rsx! { Harness { setup: Setup::new(), BackBar { title: "Credits".to_owned(), on_back: Callback::new(|()| {}), children: rsx! {} } } }
        });
        assert!(html.contains("data-testid=\"back\""), "{html}");
        assert!(html.contains("aria-label=\"Back\""), "{html}");
        assert!(html.contains("<h1>Credits</h1>"), "{html}");
    }
}
