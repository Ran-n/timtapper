/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/20 10:00:00.000000
+ Revised: 	2026/12/20 00:35:08.311017
*/

//! The Leaders section's tests: the update's report and its notices.

use std::{
    io,
    sync::{Arc, Mutex},
};

use dioxus::prelude::*;
use timtapper_events::StoreError;
use timtapper_ui_shared::{
    LeaderUpdateError, LeadersUpdated, NoticeKind,
    test_support::{Harness, Setup, render},
    use_appearance, use_notifier, use_services,
};
use tracing_subscriber::fmt::MakeWriter;

use super::{UPDATING, UpdateButton, report, update_notice};

/// The update button while an update is running.
#[component]
fn Busy() -> Element {
    use_hook(|| *UPDATING.write() = true);
    rsx! { UpdateButton {} }
}

#[test]
fn a_running_update_leaves_its_button_focusable_and_dimmed() {
    let html = render(|| rsx! { Harness { setup: Setup::new(), Busy {} } });
    let at = html
        .find("data-testid=\"update-leaders\"")
        .expect("the button is rendered");
    let tag = &html[html[..at].rfind("<button").expect("the button opens a tag")..at];
    assert!(tag.contains("aria-disabled=\"true\""), "{tag}");
    assert!(tag.contains("at-limit"), "{tag}");
    assert!(
        !tag.contains(" disabled"),
        "a disabled button would drop the focus: {tag}"
    );
}

fn english(s: &str) -> String {
    s.to_owned()
}

#[test]
fn a_clean_update_counts_what_changed() {
    let done = Ok(LeadersUpdated {
        added: 3,
        updated: 1,
        failed_portraits: 0,
    });
    assert_eq!(
        update_notice(&done, &english),
        ("Leaders updated: 3 new, 1 changed".into(), NoticeKind::Info)
    );
}

#[test]
fn missing_pictures_make_it_an_error_that_counts_them() {
    let done = Ok(LeadersUpdated {
        added: 2,
        updated: 0,
        failed_portraits: 2,
    });
    let (text, kind) = update_notice(&done, &english);
    assert_eq!(
        text,
        "Leaders updated: 2 new, 0 changed · 2 pictures could not be downloaded"
    );
    assert_eq!(kind, NoticeKind::Error);
}

#[test]
fn a_network_failure_asks_to_check_the_connection() {
    let (text, kind) = update_notice(&Err(LeaderUpdateError::Network("timeout".into())), &english);
    assert!(text.starts_with("Could not download leaders"), "{text}");
    assert_eq!(kind, NoticeKind::Error);
}

#[test]
fn another_failure_is_told_in_every_language_without_its_english_reason() {
    let failed = Err(LeaderUpdateError::Other("bad JSON".into()));
    let (text, _) = update_notice(&failed, &|s: &str| timtapper_i18n::Lang::Gl.translate(s));
    assert_eq!(text, "Non se puideron actualizar os líderes.");
    assert!(!text.contains("bad JSON"), "{text}");
}

#[test]
fn a_store_failure_is_told_as_the_store_words_it() {
    let stale = Err(LeaderUpdateError::Store(timtapper_events::StoreError::Stale));
    let (text, kind) = update_notice(&stale, &english);
    assert!(text.starts_with("Your data changed in another tab"), "{text}");
    assert_eq!(kind, NoticeKind::Error);
}

/// A leader update the store refused, reported in one tab: `stale` is the tab's stale refusal, `database` the database's
/// failure.
#[component]
fn Reports(stale: bool) -> Element {
    let appearance = use_appearance();
    let notifier = use_notifier();
    let notice = use_services().stale_notice;
    let outcome = Err(LeaderUpdateError::Store(if stale {
        StoreError::Stale
    } else {
        StoreError::Database("disk gone".into())
    }));
    use_hook(|| {
        report(&outcome, appearance, notifier, &notice);
        report(&outcome, appearance, notifier, &notice);
    });
    let posted = notifier.latest().map_or(0, |notice| notice.id);
    rsx! { p { "data-testid": "notices-posted", "{posted}" } }
}

#[derive(Clone, Default)]
struct Captured(Arc<Mutex<Vec<u8>>>);

impl io::Write for Captured {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.lock().expect("readable").extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl MakeWriter<'_> for Captured {
    type Writer = Self;

    fn make_writer(&self) -> Self::Writer {
        self.clone()
    }
}

/// Both refusals in one test: they share their log sites, which only one test thread may reach at a time.
#[test]
fn a_store_refusal_of_a_leader_update_is_logged_each_time_and_told_by_the_stale_rule() {
    let captured = Captured::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(captured.clone())
        .with_ansi(false)
        .finish();
    let (stale_html, database_html) = tracing::subscriber::with_default(subscriber, || {
        let stale = render(|| rsx! { Harness { setup: Setup::new(), Reports { stale: true } } });
        let database = render(|| rsx! { Harness { setup: Setup::new(), Reports { stale: false } } });
        (stale, database)
    });
    let log = String::from_utf8_lossy(&captured.0.lock().expect("readable")).into_owned();
    assert!(
        stale_html.contains("data-testid=\"notices-posted\">1<"),
        "told once per tab: {stale_html}"
    );
    assert_eq!(log.matches("another tab saved").count(), 2, "logged each time: {log}");
    assert!(
        database_html.contains("data-testid=\"notices-posted\">2<"),
        "{database_html}"
    );
    assert_eq!(
        log.matches("disk gone").count(),
        2,
        "logged each time, with its detail: {log}"
    );
    assert!(!database_html.contains("disk gone"), "{database_html}");
}
