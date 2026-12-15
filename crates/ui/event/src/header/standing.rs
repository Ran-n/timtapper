/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:57.395089
+ Revised: 	2026/12/15 20:14:29.326367
*/

//! Placement and players, typed in place (the Python app's (1.5.0) `ui/event_view.py`'s `_standing_fields`).

use dioxus::prelude::*;
use timtapper_events::{Event, EventChange, Refusal, StoreError};
use timtapper_ui_shared::{store_error_sentence, use_appearance, use_saved_text};

use crate::edits::{Edits, Field};

/// One of the two counts typed in place.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Count {
    Placement,
    Players,
}

impl Count {
    /// The change that stores `number` in this count.
    fn change(self, number: Option<u32>) -> EventChange {
        match self {
            Self::Placement => EventChange {
                placement: Some(number),
                ..EventChange::default()
            },
            Self::Players => EventChange {
                players: Some(number),
                ..EventChange::default()
            },
        }
    }

    /// Why a value too big for any count is refused.
    fn refusal(self) -> Refusal {
        match self {
            Self::Placement => Refusal::InvalidPlacement,
            Self::Players => Refusal::InvalidPlayers,
        }
    }

    /// The test id of the field that types this count.
    const fn testid(self) -> &'static str {
        match self {
            Self::Placement => "placement",
            Self::Players => "players",
        }
    }

    /// The text the field shows for the stored `event`: the count, or nothing when it is unknown.
    fn text(self, event: &Event) -> String {
        let stored = match self {
            Self::Placement => event.placement,
            Self::Players => event.players,
        };
        stored.map(|n| n.to_string()).unwrap_or_default()
    }
}

/// What a count's text says: cleared (unknown), a whole number, a whole number too big for any field, or something
/// that is not a whole number at all (a half-typed "3e" or a lone "-", which the field reads as no value).
#[derive(Debug, PartialEq, Eq)]
enum Typed {
    Cleared,
    Number(u32),
    TooBig,
    NotWhole,
}

/// Reads a count's typed text. Only digits make a number, so an invalid entry can't be taken for a cleared field.
fn read_count(text: &str) -> Typed {
    let text = text.trim();
    if text.is_empty() {
        return Typed::Cleared;
    }
    if !text.bytes().all(|b| b.is_ascii_digit()) {
        return Typed::NotWhole;
    }
    text.parse::<u32>().map_or(Typed::TooBig, Typed::Number)
}

/// Saves a typed count. Cleared means unknown; a number too big for any field is refused (the store never sees it);
/// an entry that is not a whole number is not saved; the store refuses a count it doesn't accept (a placement past the
/// players, say). Whether it was saved. A count that was not is put back in its field in place: the field is never
/// redrawn, so the focus stays where the person moved it.
fn save_count(edits: &Edits, text: &str, count: Count) -> bool {
    match read_count(text) {
        Typed::Cleared => edits.event_text(&count.change(None), count.testid(), |ev| count.text(ev)),
        Typed::Number(n) => edits.event_text(&count.change(Some(n)), count.testid(), |ev| count.text(ev)),
        Typed::TooBig => {
            let refusal = StoreError::Refused(count.refusal());
            let sentence = edits.appearance.with_tr(|tr| store_error_sentence(&refusal, tr));
            refuse_count(edits, count, sentence)
        }
        Typed::NotWhole => {
            tracing::warn!(event = edits.id, "a count that is not a whole number was not saved");
            let sentence = edits
                .appearance
                .tr("Not saved: type a whole number, or leave the field empty");
            refuse_count(edits, count, sentence)
        }
    }
}

/// Tells why a typed count was not saved, and shows the stored count in its field again (in place).
fn refuse_count(edits: &Edits, count: Count, sentence: String) -> bool {
    edits.restore_field(Field::Page(count.testid()), sentence, &|event| Some(count.text(event)));
    false
}

/// Placement and players, typed in place.
#[component]
pub fn Standing(event: Event, edits: Edits) -> Element {
    rsx! {
        div { class: "row", "data-testid": "standing",
            CountField { count: Count::Placement, stored: event.placement, edits: edits.clone() }
            CountField { count: Count::Players, stored: event.players, edits }
        }
    }
}

/// One count typed in place, saved when it is left and when the screen goes away with it typed (the shared saver
/// keeps only a text that differs from the last one kept).
#[component]
fn CountField(count: Count, stored: Option<u32>, edits: Edits) -> Element {
    let appearance = use_appearance();
    let tr = |s: &str| appearance.tr(s);
    let label = match count {
        Count::Placement => tr("Placement"),
        Count::Players => tr("Players"),
    };
    let text = stored.map(|n| n.to_string()).unwrap_or_default();
    let saved = use_saved_text(
        text.clone(),
        str::trim,
        Callback::new(move |typed: String| save_count(&edits, &typed, count)),
    );
    rsx! {
        label { class: "field dense grow", "data-testid": count.testid(),
            span { class: "field-label", "{label}" }
            if count == Count::Placement {
                span { class: "muted", "#" }
            }
            // text, not a number field: a number field reads "3e" as no value at all, so it could not be told from a
            // cleared field; the digits are read here (`read_count`)
            input {
                r#type: "text",
                inputmode: "numeric",
                value: "{text}",
                "aria-label": "{label}",
                oninput: move |e| saved.typing(e.value()),
                onchange: move |e| saved.keep(&e.value()),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use dioxus::prelude::*;
    use timtapper_events::{EventStore, EventType, NewEvent};
    use timtapper_ui_shared::{
        test_support::{Harness, Setup, render_with},
        use_appearance, use_confirmer, use_notifier, use_services,
    };

    use super::{Count, Typed, read_count, save_count};
    use crate::edits::Edits;

    /// What a test types into the placement field of event `id`, in a setup holding it.
    #[derive(Clone, PartialEq)]
    struct Typing {
        setup: Setup,
        id: i64,
        text: &'static str,
    }

    /// Types `text` into the placement field as the screen's field does, once on the first render.
    #[component]
    fn Types(id: i64, text: &'static str) -> Element {
        let refusals = use_signal(|| 0_u32);
        let edits = Edits {
            id,
            services: use_services(),
            appearance: use_appearance(),
            notifier: use_notifier(),
            confirmer: use_confirmer(),
            refusals,
        };
        use_hook(move || {
            save_count(&edits, text, Count::Placement);
        });
        // how many redraws the save asked for: a refused count is put back in its field, not redrawn
        let redraws = refusals();
        rsx! { span { "data-testid": "redraws", "{redraws}" } }
    }

    /// The screen after `typing` was entered, as HTML (with the notices the entry raised).
    fn typed(typing: Typing) -> String {
        render_with(
            |t: Typing| rsx! { Harness { setup: t.setup.clone(), Types { id: t.id, text: t.text } } },
            typing,
        )
    }

    /// An event with `placement` stored (or none), and its id.
    fn event_with(placement: Option<u32>) -> (Setup, i64) {
        let setup = Setup::new();
        let mut store = setup.store.clone();
        let event = store
            .create_event(&NewEvent {
                name: "Locals".into(),
                event_type: EventType::from_key("locals").expect("a type"),
                date: "2026-10-05".into(),
                leader: None,
            })
            .expect("created");
        if placement.is_some() {
            let change = Count::Placement.change(placement);
            store.update_event(event.id, &change).expect("stored");
        }
        (setup, event.id)
    }

    #[test]
    fn a_typed_whole_number_is_saved() {
        let (setup, id) = event_with(None);
        let _ = typed(Typing {
            setup: setup.clone(),
            id,
            text: "3",
        });
        assert_eq!(setup.store.event(id).expect("the event").placement, Some(3));
    }

    #[test]
    fn a_cleared_count_is_saved_as_unknown() {
        let (setup, id) = event_with(Some(3));
        let _ = typed(Typing {
            setup: setup.clone(),
            id,
            text: "",
        });
        assert_eq!(setup.store.event(id).expect("the event").placement, None);
    }

    #[test]
    fn an_invalid_entry_is_not_saved_and_is_said_so() {
        let (setup, id) = event_with(Some(3));
        let html = typed(Typing {
            setup: setup.clone(),
            id,
            text: "3e",
        });
        assert_eq!(setup.store.event(id).expect("the event").placement, Some(3));
        assert!(
            html.contains("Not saved: type a whole number, or leave the field empty"),
            "{html}"
        );
        assert!(
            html.contains("data-testid=\"redraws\">0<"),
            "the field is put back in place, the screen is not redrawn: {html}"
        );
    }

    #[test]
    fn a_number_too_big_for_a_count_is_refused_in_place_without_a_redraw() {
        let (setup, id) = event_with(Some(3));
        let html = typed(Typing {
            setup: setup.clone(),
            id,
            text: "99999999999999",
        });
        assert_eq!(setup.store.event(id).expect("the event").placement, Some(3));
        assert!(
            html.contains("data-testid=\"redraws\">0<"),
            "no redraw, so the focus stays: {html}"
        );
        assert!(
            !html.contains("99999999999999"),
            "the refused value is not shown: {html}"
        );
    }

    #[test]
    fn a_store_refused_count_is_told_and_restored_in_place_without_a_redraw() {
        let (setup, id) = event_with(Some(3));
        let zero = typed(Typing {
            setup: setup.clone(),
            id,
            text: "0",
        });
        assert!(zero.contains("placement must be a whole number from 1 to"), "{zero}");
        assert!(
            zero.contains("data-testid=\"redraws\">0<"),
            "no redraw, so the focus stays: {zero}"
        );
        assert_eq!(setup.store.event(id).expect("the event").placement, Some(3));
    }

    #[test]
    fn a_placement_past_the_players_is_refused_in_place_without_a_redraw() {
        let (setup, id) = event_with(Some(3));
        let mut store = setup.store.clone();
        store
            .update_event(id, &Count::Players.change(Some(5)))
            .expect("players stored");
        let html = typed(Typing {
            setup: setup.clone(),
            id,
            text: "9",
        });
        assert!(html.contains("placement 9 is past the 5 players"), "{html}");
        assert!(
            html.contains("data-testid=\"redraws\">0<"),
            "no redraw, so the focus stays: {html}"
        );
        assert_eq!(setup.store.event(id).expect("the event").placement, Some(3));
    }

    #[test]
    fn an_empty_field_is_a_cleared_count() {
        assert_eq!(read_count(""), Typed::Cleared);
        assert_eq!(read_count("   "), Typed::Cleared);
    }

    #[test]
    fn digits_are_a_number_and_surrounding_spaces_are_ignored() {
        assert_eq!(read_count("3"), Typed::Number(3));
        assert_eq!(read_count(" 32 "), Typed::Number(32));
    }

    #[test]
    fn an_entry_that_is_not_a_whole_number_is_not_read_as_cleared() {
        for text in ["3e", "-", "1.5", "+4", "١"] {
            assert_eq!(read_count(text), Typed::NotWhole, "{text}");
        }
    }

    #[test]
    fn a_number_too_big_for_a_count_is_told_apart_from_one_not_typed() {
        assert_eq!(read_count("99999999999999"), Typed::TooBig);
    }
}
