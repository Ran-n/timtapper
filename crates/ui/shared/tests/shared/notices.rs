/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 11:33:20.699193
+ Revised: 	2026/12/20 02:58:46.665963
*/

//! The notices a screen posts: a failure is an alert, so a screen reader announces it at once; a plain note waits
//! its turn as a status.

use dioxus::prelude::*;
use timtapper_events::StoreError;
use timtapper_ui_shared::{
    NoticeOnce, Reporter, StaleBanner, tell_not_kept,
    test_support::{Harness, Setup, render_with},
    use_notifier, use_services,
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

/// A database the browser didn't keep, told from the scope the screen is in (where its notifier is).
#[component]
fn KeepFails() -> Element {
    use_hook(|| {
        tell_not_kept(
            Reporter::here(),
            &NoticeOnce::default(),
            &StoreError::Database("quota exceeded".into()),
        );
    });
    rsx! {}
}

fn keep_failure_page(setup: Setup) -> Element {
    rsx! { Harness { setup, KeepFails {} } }
}

#[test]
fn a_database_that_is_not_kept_reaches_the_notifier_as_an_alert() {
    let html = render_with(keep_failure_page, Setup::new());
    assert!(html.contains("role=\"alert\""), "{html}");
    // a device has no browser to export from: it reads the store's sentence, the web the browser's
    if cfg!(target_arch = "wasm32") {
        assert!(html.contains("export a backup before closing the page"), "{html}");
    } else {
        assert!(html.contains("Could not save the change."), "{html}");
        assert!(!html.contains("this browser"), "{html}");
    }
}

/// A tab that stopped saving: its stale banner is on screen, and a keep refused for it is told from the same scope.
#[component]
fn StaleTab() -> Element {
    let services = use_services();
    let reporter = Reporter::here();
    let notice = services.stale_notice.clone();
    use_hook(move || services.met(&StoreError::Stale));
    use_effect(move || tell_not_kept(reporter, &notice, &StoreError::Stale));
    rsx! { StaleBanner {} }
}

#[test]
fn a_stale_tab_with_its_banner_on_screen_gets_no_second_notice() {
    let html = render_with(stale_page, ());
    assert!(html.contains("data-testid=\"stale-banner\""), "{html}");
    assert!(!html.contains("notice-error"), "the banner says it already: {html}");
}

fn stale_page((): ()) -> Element {
    rsx! { Harness { setup: Setup::new(), StaleTab {} } }
}
