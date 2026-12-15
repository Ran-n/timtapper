/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 11:33:20.699193
+ Revised: 	2026/12/15 11:33:20.699193
*/

//! The notices a screen posts: a failure is an alert, so a screen reader announces it at once; a plain note waits
//! its turn as a status.

use dioxus::prelude::*;
use timtapper_ui_shared::{
    test_support::{Harness, Setup, render_with},
    use_notifier,
};

/// Posts a failure as the first render runs.
#[component]
fn PostsFailure() -> Element {
    let notifier = use_notifier();
    use_hook(move || notifier.error("Could not read that file"));
    rsx! {}
}

/// Posts a plain note as the first render runs.
#[component]
fn PostsNote() -> Element {
    let notifier = use_notifier();
    use_hook(move || notifier.info("Saved"));
    rsx! {}
}

fn failure_page(setup: Setup) -> Element {
    rsx! { Harness { setup, PostsFailure {} } }
}

fn note_page(setup: Setup) -> Element {
    rsx! { Harness { setup, PostsNote {} } }
}

#[test]
fn an_error_notice_is_an_alert() {
    let html = render_with(failure_page, Setup::new());
    assert!(html.contains("role=\"alert\""), "{html}");
    assert!(html.contains("Could not read that file"), "{html}");
}

#[test]
fn a_plain_note_is_a_status() {
    let html = render_with(note_page, Setup::new());
    assert!(html.contains("role=\"status\""), "{html}");
    assert!(!html.contains("role=\"alert\""), "{html}");
}
