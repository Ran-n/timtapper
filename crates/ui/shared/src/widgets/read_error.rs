/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 20:10:00.000000
+ Revised: 	2026/12/20 02:24:05.482844
*/

//! A read that failed, told where the data would have been (a screen's list, its page, a tab's body). It is an alert,
//! so a screen reader announces it at once.

use dioxus::prelude::*;

/// The sentence of a failed read, as an alert; `data-testid="read-error"` is the test hook every screen shares.
#[component]
pub fn ReadError(sentence: String) -> Element {
    rsx! {
        p { class: "text error", role: "alert", "data-testid": "read-error", "{sentence}" }
    }
}

#[cfg(test)]
mod tests {
    use dioxus::prelude::*;

    use super::ReadError;
    use crate::test_support::render;

    #[test]
    fn a_failed_read_is_an_alert_with_its_sentence() {
        let html = render(|| rsx! { ReadError { sentence: "Could not read the data.".to_owned() } });
        assert!(html.contains("role=\"alert\""), "{html}");
        assert!(html.contains("data-testid=\"read-error\""), "{html}");
        assert!(html.contains("Could not read the data."), "{html}");
    }
}
