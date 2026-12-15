/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/14 19:24:16.612740
+ Revised: 	2026/12/15 20:14:29.499782
*/

//! The opened rounds kept per event, the latest shown first; the event screen's failures and its menu.

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;

use dioxus::prelude::*;
use timtapper_events::{EventStore, EventType, Kind, NewEvent, ROUNDS_MAX, Refusal, StoreError};
use timtapper_ui_shared::{
    Confirmer, Services,
    test_support::{Harness, Setup, render},
    use_services,
};

use super::rounds::{AddRound, Room};
use super::{ReadFailure, TopBar, ask_delete, is_missing, page_edits};
use crate::open_rounds::{KEPT_EVENTS, kept_open_rounds, open_after_delete, open_rounds_key};

/// The add buttons of an event with `room` left.
#[component]
fn Adding(room: Room) -> Element {
    let services: Services = use_services();
    let edits = page_edits(1, services, use_signal(|| 0_u32));
    rsx! { AddRound { kind: Kind::Swiss, edits, room } }
}

#[test]
fn an_event_with_room_offers_the_add_buttons_enabled() {
    let html = render(|| rsx! { Harness { setup: Setup::new(), Adding { room: Room::Free } } });
    assert!(html.contains("data-testid=\"add-round\""), "{html}");
    assert!(!html.contains(" disabled"), "{html}");
    assert!(html.contains("aria-disabled=\"false\""), "{html}");
    assert!(!html.contains("rounds-full"), "{html}");
}

#[test]
fn a_full_event_disables_the_add_buttons_and_says_why() {
    let html = render(|| rsx! { Harness { setup: Setup::new(), Adding { room: Room::Full } } });
    // aria-disabled keeps the button focusable: a native disabled one would drop the focus
    assert!(!html.contains(" disabled"), "{html}");
    assert_eq!(html.matches("aria-disabled=\"true\"").count(), 2, "{html}");
    assert!(html.contains("class=\"outlined-button tall at-limit\""), "{html}");
    assert!(html.contains("aria-describedby=\"rounds-full\""), "{html}");
    assert!(html.contains(&format!("This event has {ROUNDS_MAX} rounds")), "{html}");
}

#[test]
fn an_event_is_full_exactly_at_the_rounds_the_store_holds() {
    assert!(matches!(Room::of(ROUNDS_MAX - 1), Room::Free));
    assert!(matches!(Room::of(ROUNDS_MAX), Room::Full));
}

#[test]
fn each_events_opened_rounds_come_back_for_it_alone() {
    let kept = open_rounds_key(None, 7, &BTreeSet::from([1, 3]));
    assert_eq!(kept, "7:1,3");
    let kept = open_rounds_key(Some(&kept), 8, &BTreeSet::from([2]));
    assert_eq!(kept, "8:2;7:1,3", "the latest shown first");
    assert_eq!(kept_open_rounds(Some(&kept), 7), BTreeSet::from([1, 3]));
    assert_eq!(kept_open_rounds(Some(&kept), 8), BTreeSet::from([2]));
    assert!(
        kept_open_rounds(Some(&kept), 9).is_empty(),
        "another event starts folded"
    );
    let closed = open_rounds_key(Some(&kept), 7, &BTreeSet::new());
    assert_eq!(closed, "8:2", "an event with nothing open is left out");
}

#[test]
fn only_the_latest_events_are_kept() {
    let mut kept = String::new();
    for event in 0..100 {
        kept = open_rounds_key(Some(&kept), event, &BTreeSet::from([1]));
    }
    assert_eq!(kept.split(';').count(), KEPT_EVENTS);
    assert_eq!(kept_open_rounds(Some(&kept), 99), BTreeSet::from([1]));
    assert!(kept_open_rounds(Some(&kept), 0).is_empty());
}

#[test]
fn nothing_kept_or_a_mangled_value_opens_nothing() {
    assert!(kept_open_rounds(None, 7).is_empty());
    assert!(kept_open_rounds(Some(""), 7).is_empty());
    assert!(kept_open_rounds(Some("seven:1"), 7).is_empty());
    assert_eq!(kept_open_rounds(Some("7:1,x,4"), 7), BTreeSet::from([1, 4]));
    assert_eq!(open_rounds_key(Some("junk;;8"), 7, &BTreeSet::new()), "");
}

#[test]
fn a_deleted_round_takes_its_open_state_with_it_and_the_later_ones_follow_their_renumbering() {
    // rounds 2 and 3 are open; round 2 is deleted, so the old round 3 is round 2 now and stays open
    assert_eq!(open_after_delete(&BTreeSet::from([2, 3]), 2), BTreeSet::from([2]));
    // only a round after the deleted one is open: it moves down a number
    assert_eq!(open_after_delete(&BTreeSet::from([4]), 2), BTreeSet::from([3]));
    // only a round before the deleted one is open: nothing changes
    assert_eq!(open_after_delete(&BTreeSet::from([1]), 2), BTreeSet::from([1]));
    assert!(open_after_delete(&BTreeSet::from([2]), 2).is_empty());
}

#[test]
fn only_a_missing_event_sends_the_person_back_to_the_list() {
    assert!(is_missing(&StoreError::Refused(Refusal::EventNotFound(9))));
    assert!(!is_missing(&StoreError::Database("locked".into())));
    assert!(!is_missing(&StoreError::Refused(Refusal::NameRequired)));
}

#[component]
fn Unreadable() -> Element {
    let attempt = use_signal(|| 0_u32);
    rsx! {
        ReadFailure {
            sentence: "Could not read the data (locked)".to_owned(),
            on_back: Callback::new(|()| {}),
            attempt,
        }
    }
}

#[test]
fn an_event_the_store_cannot_read_says_why_and_offers_a_retry() {
    let html = render(|| rsx! { Harness { setup: Setup::new(), Unreadable {} } });
    assert!(html.contains("Could not read the data (locked)"), "{html}");
    assert!(html.contains("data-testid=\"retry\""), "{html}");
    assert!(!html.contains("That event no longer exists"), "{html}");
}

#[component]
fn MenuOpen() -> Element {
    let services: Services = use_services();
    let menu = use_signal(|| true);
    let refusals = use_signal(|| 0_u32);
    let edits = page_edits(1, services, refusals);
    rsx! { TopBar { on_back: Callback::new(|()| {}), menu, edits } }
}

#[test]
fn the_open_menu_is_a_labelled_menu_with_its_button_marked_open() {
    let html = render(|| rsx! { Harness { setup: Setup::new(), MenuOpen {} } });
    assert!(html.contains("role=\"menu\""), "{html}");
    assert!(html.contains("aria-expanded=\"true\""), "{html}");
    assert!(html.contains("data-testid=\"delete-event\""), "{html}");
}

thread_local! {
    /// The confirm question the probe's page asked, handed to the test with the event it is about.
    static ASKED: RefCell<Option<Confirmer>> = const { RefCell::new(None) };
    /// The event the probe's page deletes.
    static ASKED_ID: Cell<i64> = const { Cell::new(0) };
}

/// A router with one screen, which asks the delete question the way the event's ⋮ menu does.
#[derive(Routable, Clone, PartialEq, Debug)]
enum Probe {
    #[route("/")]
    Asking {},
}

/// The probe's screen: it asks the question on mount and keeps the confirmer for the test.
#[component]
fn Asking() -> Element {
    let services: Services = use_services();
    let edits = page_edits(ASKED_ID.with(Cell::get), services, use_signal(|| 0_u32));
    let confirmer = edits.confirmer;
    use_hook(move || ask_delete(&edits, ASKED_ID.with(Cell::get), navigator()));
    ASKED.with_borrow_mut(|asked| *asked = Some(confirmer));
    rsx! {}
}

/// The confirm dialog is a sibling of the router, as in the shell.
fn probe_app(setup: Setup) -> Element {
    rsx! { Harness { setup, Router::<Probe> {} } }
}

#[test]
fn a_delete_answered_outside_the_router_deletes_and_leaves_for_the_list() {
    let setup = Setup::new();
    let event = setup
        .store
        .clone()
        .create_event(&NewEvent {
            name: "Locals".into(),
            event_type: EventType::from_key("locals").expect("a type"),
            date: "2026-10-05".into(),
            leader: None,
        })
        .expect("created");
    ASKED_ID.with(|id| id.set(event.id));
    let mut dom = VirtualDom::new_with_props(probe_app, setup.clone());
    dom.rebuild_in_place();
    let confirmer = ASKED.with_borrow(|asked| *asked).expect("the page asked the question");
    // the dialog answers from the root scope, where no router is: the delete must not need one
    dom.in_scope(ScopeId::ROOT, || confirmer.answer_yes());
    assert!(
        setup.store.events().expect("readable").is_empty(),
        "the event was deleted"
    );
}
