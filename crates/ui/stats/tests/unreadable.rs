/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/20 02:24:01.218271
+ Revised: 	2026/12/22 19:33:14.906397
*/

//! The Stats tab when the store can't read the events: the person is told why, and the log says it once per failure,
//! however often the tab redraws.

use std::cell::RefCell;

use dioxus::prelude::*;
use timtapper_ui_shared::{
    Services,
    test_support::{Harness, Setup, Unreadable, logged, redraw_after_write},
    use_services,
};
use timtapper_ui_stats::StatsTab;

thread_local! {
    /// The tab's services, taken while it rendered so a test can write (a redraw).
    static TAB_SERVICES: RefCell<Option<Services>> = const { RefCell::new(None) };
}

/// The Stats tab, keeping its services for the test.
#[component]
fn Tab() -> Element {
    let services = use_services();
    use_hook(move || TAB_SERVICES.with_borrow_mut(|s| *s = Some(services.clone())));
    // the handle goes when the screen does, so the database file closes before its folder is removed
    use_drop(|| TAB_SERVICES.with_borrow_mut(|s| *s = None));
    rsx! { StatsTab { on_open: Callback::new(|_: i64| {}) } }
}

fn tab_app(setup: Setup) -> Element {
    rsx! { Harness { setup, Tab {} } }
}

#[test]
fn a_stats_tab_that_cannot_read_its_events_says_why_and_logs_it_once_however_often_it_redraws() {
    let fixture = Unreadable::new();
    fixture.break_reads();
    let mut dom = VirtualDom::new_with_props(tab_app, fixture.setup.clone());
    let mut html = String::new();
    let log = logged(|| {
        dom.rebuild_in_place();
        let services = TAB_SERVICES.with_borrow(Clone::clone).expect("the tab's services");
        let _ = redraw_after_write(&mut dom, &services);
        html = redraw_after_write(&mut dom, &services);
    });
    assert_eq!(log.matches("events unreadable").count(), 1, "{log}");
    assert!(log.contains("no such table"), "{log}");
    assert!(html.contains("Could not read the data."), "{html}");
    assert!(!html.contains("no such table"), "{html}");
}
