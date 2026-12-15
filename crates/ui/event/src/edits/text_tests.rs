/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 19:10:00.000000
+ Revised: 	2026/12/15 20:21:22.216223
*/

//! The typed text fields' saves (the name, the event's notes, a round's notes), rendered by the harness: a refused save
//! tells why and keeps the screen in place (the field is put back in place, never redrawn).

use dioxus::prelude::*;
use timtapper_events::{EventChange, EventStore, EventType, Kind, NewEvent, NewRound, StoreError};
use timtapper_storage::Write;
use timtapper_ui_shared::{
    test_support::{Harness, Setup, render_with},
    use_appearance, use_confirmer, use_notifier, use_services,
};

use crate::edits::Edits;

/// The save a typed field makes on its leaving.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Attempt {
    /// The name, left blank: the store refuses it.
    BlankName,
    /// The event's notes, whose write fails.
    Notes,
    /// Round 1's notes, whose write fails.
    RoundNotes,
}

impl Attempt {
    /// Makes the save, as the field's callback does.
    fn save(self, edits: &Edits) {
        match self {
            Self::BlankName => {
                let change = EventChange {
                    name: Some(String::new()),
                    ..EventChange::default()
                };
                let _ = edits.event_text(&change, "name", |ev| ev.name.clone());
            }
            Self::Notes => {
                let change = EventChange {
                    notes: Some("A note".into()),
                    ..EventChange::default()
                };
                let _ = edits.event_text(&change, "notes", |ev| ev.notes.clone());
            }
            Self::RoundNotes => {
                let _ = edits.round_notes(1, "A round note");
            }
        }
    }
}

/// The scene: the event `id` of `setup`, and the save made on its first render.
#[derive(Clone, PartialEq)]
struct Scene {
    setup: Setup,
    id: i64,
    attempt: Attempt,
}

/// Makes `attempt` on the first render, and shows how many redraws it asked for.
#[component]
fn Saves(id: i64, attempt: Attempt) -> Element {
    let refusals = use_signal(|| 0_u32);
    let edits = Edits {
        id,
        services: use_services(),
        appearance: use_appearance(),
        notifier: use_notifier(),
        confirmer: use_confirmer(),
        refusals,
    };
    use_hook(move || attempt.save(&edits));
    let redraws = refusals();
    rsx! { span { "data-testid": "redraws", "{redraws}" } }
}

fn saving(scene: Scene) -> Element {
    rsx! { Harness { setup: scene.setup, Saves { id: scene.id, attempt: scene.attempt } } }
}

/// The screen after `attempt` was made on event `id` of `setup`, as HTML.
fn after(setup: &Setup, id: i64, attempt: Attempt) -> String {
    render_with(
        saving,
        Scene {
            setup: setup.clone(),
            id,
            attempt,
        },
    )
}

/// An event named "Locals" with a Bye as its round 1, and the event's id.
fn event_with_a_round(setup: &Setup) -> i64 {
    let mut store = setup.store.clone();
    let event = store
        .create_event(&NewEvent {
            name: "Locals".into(),
            event_type: EventType::from_key("locals").expect("a type"),
            date: "2026-10-05".into(),
            leader: None,
        })
        .expect("created");
    store
        .add_round(
            event.id,
            &NewRound {
                opponent: None,
                kind: Kind::Bye,
                best_of: None,
            },
        )
        .expect("the round");
    event.id
}

#[test]
fn a_blank_name_is_told_and_the_screen_is_not_redrawn() {
    let setup = Setup::new();
    let id = event_with_a_round(&setup);
    let html = after(&setup, id, Attempt::BlankName);
    assert!(html.contains("event name is required"), "{html}");
    assert!(
        html.contains("data-testid=\"redraws\">0<"),
        "the field is restored in place: {html}"
    );
    assert_eq!(setup.store.event(id).expect("the event").name, "Locals");
}

#[test]
fn a_refused_notes_save_is_told_and_the_screen_is_not_redrawn() {
    let setup = Setup::new();
    let id = event_with_a_round(&setup);
    setup
        .store
        .fail_next(Write::UpdateEvent, StoreError::Database("disk gone".into()));
    let html = after(&setup, id, Attempt::Notes);
    assert!(html.contains("Could not save the change (disk gone)"), "{html}");
    assert!(
        html.contains("data-testid=\"redraws\">0<"),
        "no redraw, so the focus stays: {html}"
    );
    assert_eq!(setup.store.event(id).expect("the event").notes, "");
}

#[test]
fn a_refused_round_notes_save_is_told_and_the_screen_is_not_redrawn() {
    let setup = Setup::new();
    let id = event_with_a_round(&setup);
    setup
        .store
        .fail_next(Write::UpdateRound, StoreError::Database("disk gone".into()));
    let html = after(&setup, id, Attempt::RoundNotes);
    assert!(html.contains("Could not save the change (disk gone)"), "{html}");
    assert!(
        html.contains("data-testid=\"redraws\">0<"),
        "no redraw, so the focus stays: {html}"
    );
}

#[test]
fn a_refused_save_whose_stored_text_cannot_be_read_tells_both_reasons() {
    // the event is missing, so the store can't read the text back either
    let setup = Setup::new();
    setup
        .store
        .fail_next(Write::UpdateEvent, StoreError::Database("disk gone".into()));
    let missing = 9_999;
    let html = after(&setup, missing, Attempt::Notes);
    assert!(html.contains("Could not save the change (disk gone)"), "{html}");
    assert!(html.contains("event 9999 not found"), "{html}");
    assert!(
        html.contains("data-testid=\"redraws\">1<"),
        "the screen is redrawn from what's stored: {html}"
    );
}

/// Asks for the name a type change keeps when the other names can't be read, once on the first render.
#[component]
fn KeepsName(id: i64) -> Element {
    let refusals = use_signal(|| 0_u32);
    let edits = Edits {
        id,
        services: use_services(),
        appearance: use_appearance(),
        notifier: use_notifier(),
        confirmer: use_confirmer(),
        refusals,
    };
    let kept = use_hook(|| edits.name_or_keep(Err(StoreError::Database("names gone".into()))));
    rsx! { span { "data-testid": "kept", "{kept:?}" } }
}

#[test]
fn an_unreadable_name_keeps_the_name_and_tells_why() {
    let setup = Setup::new();
    let id = event_with_a_round(&setup);
    let html = render_with(
        |scene: Scene| rsx! { Harness { setup: scene.setup, KeepsName { id: scene.id } } },
        Scene {
            setup,
            id,
            attempt: Attempt::Notes,
        },
    );
    assert!(html.contains("data-testid=\"kept\">None<"), "{html}");
    assert!(html.contains("Could not read the data (names gone)"), "{html}");
    assert!(html.contains("The name stays as it is."), "{html}");
}
