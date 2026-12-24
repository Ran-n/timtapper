/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/20 02:24:00.559188
+ Revised: 	2026/12/25 00:04:28.750340
*/

//! The event screen when the store can't read the event: the real read path (a database file that a second connection
//! breaks or locks, so the reads fail with SQLite's own words), the sentence the person sees, the log (once per
//! failure) and the banners in the top area above it.

use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use timtapper_events::StoreError;
use timtapper_ui_shared::{
    Schedule, Services, UpdateActions, UpdateError, UpdateState, UpdateStatus, UpdateTask, Updates,
    test_support::{Harness, Setup, Unreadable, logged, redraw_after_write},
    use_services,
};

use super::EventPage;

thread_local! {
    /// The services of the screen under test, handed out so a test can write (a redraw) or mark the tab stale.
    static PAGE_SERVICES: RefCell<Option<Services>> = const { RefCell::new(None) };
}

/// Acts as the app's update check does: an update that failed its checksum, so the update banner is on screen.
struct Quiet;

impl UpdateActions for Quiet {
    fn check_now(&self) {}
    fn install(&self) {}
    fn cancel(&self) {}
    fn skip(&self) {}
    fn stop_skipping(&self) {}
    fn set_automatic(&self, _schedule: Schedule) {}
    fn restart_now(&self) {}
    fn hide_banner(&self) {}
}

fn failed_update() -> UpdateState {
    UpdateState {
        version: "2.0.0".into(),
        status: UpdateStatus::SourceBuild,
        task: UpdateTask::Idle,
        automatic: false,
        hidden: None,
        newer_data: false,
        error: Some(UpdateError::Checksum {
            version: "2.0.1".into(),
        }),
    }
}

/// The event screen as the app shows it: with the update state provided above it.
#[component]
fn Watched(id: i64) -> Element {
    let services: Services = use_services();
    use_hook(move || PAGE_SERVICES.with_borrow_mut(|s| *s = Some(services.clone())));
    // the handle goes when the screen does, so the database file closes before its folder is removed
    use_drop(|| PAGE_SERVICES.with_borrow_mut(|s| *s = None));
    use_context_provider(|| Updates {
        state: Signal::new(failed_update()),
        actions: Rc::new(Quiet),
    });
    let menu = use_signal(|| false);
    let merged = use_signal(|| None::<i64>);
    rsx! { EventPage { id, on_back: Callback::new(|()| {}), menu, merged } }
}

#[derive(Clone, PartialEq)]
struct Screen {
    setup: Setup,
    id: i64,
}

fn screen_app(screen: Screen) -> Element {
    rsx! { Harness { setup: screen.setup, Watched { id: screen.id } } }
}

/// The screen's services, as the page took them while it rendered.
fn page_services() -> Services {
    PAGE_SERVICES.with_borrow(Clone::clone).expect("the screen's services")
}

fn screen_of(unreadable: &Unreadable) -> VirtualDom {
    let screen = Screen {
        setup: unreadable.setup.clone(),
        id: unreadable.id,
    };
    VirtualDom::new_with_props(screen_app, screen)
}

/// The sticky top area: the banners and the title bar, before the screen's body.
fn top_area(html: &str) -> &str {
    let start = html.find("class=\"top-area\"").expect("a top area");
    let end = html[start..]
        .find("class=\"screen\"")
        .map_or(html.len(), |at| start + at);
    &html[start..end]
}

#[test]
fn an_unreadable_event_says_why_and_is_logged_once_however_often_the_screen_redraws() {
    let fixture = Unreadable::new();
    let mut dom = screen_of(&fixture);
    fixture.break_reads();
    let mut html = String::new();
    let log = logged(|| {
        dom.rebuild_in_place();
        let services = page_services();
        let _ = redraw_after_write(&mut dom, &services);
        html = redraw_after_write(&mut dom, &services);
    });
    assert_eq!(log.matches("event unreadable").count(), 1, "{log}");
    assert!(log.contains("no such table"), "the English detail is logged: {log}");
    assert!(html.contains("Could not read the data."), "{html}");
    assert!(
        !html.contains("no such table"),
        "the English detail is not shown: {html}"
    );
    assert!(html.contains("data-testid=\"retry\""), "{html}");
}

#[test]
fn a_failure_after_a_good_read_is_logged_again_and_a_good_read_logs_nothing() {
    let fixture = Unreadable::new();
    let mut dom = screen_of(&fixture);
    let good = logged(|| dom.rebuild_in_place());
    assert_eq!(good.matches("event unreadable").count(), 0, "{good}");
    fixture.break_reads();
    let first = logged(|| {
        let _ = redraw_after_write(&mut dom, &page_services());
    });
    assert_eq!(first.matches("event unreadable").count(), 1, "{first}");
    fixture.mend_reads();
    let mut mended = String::new();
    let back = logged(|| mended = redraw_after_write(&mut dom, &page_services()));
    assert_eq!(back.matches("event unreadable").count(), 0, "{back}");
    assert!(!mended.contains("Could not read the data."), "{mended}");
    fixture.break_reads();
    let again = logged(|| {
        let _ = redraw_after_write(&mut dom, &page_services());
    });
    assert_eq!(
        again.matches("event unreadable").count(),
        1,
        "a new failure is logged: {again}"
    );
}

#[test]
fn two_different_read_errors_in_a_row_are_two_failures_and_both_are_logged() {
    let fixture = Unreadable::new();
    let mut dom = screen_of(&fixture);
    dom.rebuild_in_place();
    fixture.break_reads();
    let first = logged(|| {
        let _ = redraw_after_write(&mut dom, &page_services());
    });
    assert_eq!(first.matches("event unreadable").count(), 1, "{first}");
    // the table is back, but its name column is gone: no read succeeds in between, and the error changes
    fixture.mend_reads();
    fixture.break_name_column();
    let second = logged(|| {
        let _ = redraw_after_write(&mut dom, &page_services());
    });
    assert_eq!(
        second.matches("event unreadable").count(),
        1,
        "a different error is logged: {second}"
    );
    assert!(second.contains("no such column"), "{second}");
}

#[test]
fn the_update_and_stale_banners_sit_in_the_top_area_of_an_unreadable_event() {
    let fixture = Unreadable::new();
    let mut dom = screen_of(&fixture);
    fixture.break_reads();
    dom.rebuild_in_place();
    let services = page_services();
    dom.in_scope(ScopeId::ROOT, || services.met(&StoreError::Stale));
    let html = redraw_after_write(&mut dom, &services);
    let top = top_area(&html);
    assert!(top.contains("data-testid=\"update-banner\""), "{html}");
    assert!(top.contains("data-testid=\"stale-banner\""), "{html}");
    assert!(
        !top.contains("Could not read the data."),
        "the sentence is in the body: {html}"
    );
    assert!(html.contains("Could not read the data."), "{html}");
}
