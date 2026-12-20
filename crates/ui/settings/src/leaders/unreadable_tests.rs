/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/20 02:24:00.919614
+ Revised: 	2026/12/20 02:24:00.919614
*/

//! Settings' Leaders section when the store can't read the leaders: the person is told why, and the log says it once per failure,
//! however often the section redraws.

use std::cell::RefCell;

use dioxus::prelude::*;
use timtapper_ui_shared::{
    Services,
    test_support::{Harness, Setup, Unreadable, logged, redraw_after_write},
    use_services,
};

use super::Leaders;

thread_local! {
    /// The section's services, taken while it rendered so a test can write (a redraw).
    static TAB_SERVICES: RefCell<Option<Services>> = const { RefCell::new(None) };
}

/// The section, keeping its services for the test.
#[component]
fn Tab() -> Element {
    let services = use_services();
    use_hook(move || TAB_SERVICES.with_borrow_mut(|s| *s = Some(services.clone())));
    // the handle goes when the screen does, so the database file closes before its folder is removed
    use_drop(|| TAB_SERVICES.with_borrow_mut(|s| *s = None));
    rsx! { Leaders {} }
}

fn tab_app(setup: Setup) -> Element {
    rsx! { Harness { setup, Tab {} } }
}

#[test]
fn a_leader_count_that_cannot_be_read_says_why_and_is_logged_once_however_often_it_redraws() {
    let fixture = Unreadable::new();
    fixture.break_leaders();
    let mut dom = VirtualDom::new_with_props(tab_app, fixture.setup.clone());
    let mut html = String::new();
    let log = logged(|| {
        dom.rebuild_in_place();
        let services = TAB_SERVICES.with_borrow(Clone::clone).expect("the section's services");
        let _ = redraw_after_write(&mut dom, &services);
        html = redraw_after_write(&mut dom, &services);
    });
    assert_eq!(log.matches("leader count unreadable").count(), 1, "{log}");
    assert!(log.contains("no such table"), "{log}");
    assert!(html.contains("Could not read the data."), "{html}");
    assert!(!html.contains("no such table"), "{html}");
}
