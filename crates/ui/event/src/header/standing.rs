/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:57.395089
+ Revised: 	2026/12/15 15:45:57.465212
*/

//! Placement and players, typed in place (the Python app's (1.5.0) `ui/event_view.py`'s `_standing_fields`).

use dioxus::prelude::*;
use timtapper_events::{Event, EventChange, Refusal};
use timtapper_ui_shared::{use_appearance, use_saved_text};

use crate::edits::Edits;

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
/// an entry that is not a whole number is not saved, and the person is told why.
fn save_count(edits: &Edits, text: &str, count: Count) {
    match read_count(text) {
        Typed::Cleared => edits.event(&count.change(None)),
        Typed::Number(n) => edits.event(&count.change(Some(n))),
        Typed::TooBig => edits.refuse(count.refusal()),
        Typed::NotWhole => {
            tracing::warn!(event = edits.id, "a count that is not a whole number was not saved");
            edits.notifier.error(
                edits
                    .appearance
                    .tr("Not saved: type a whole number, or leave the field empty"),
            );
            // the field's text ("3e") was kept as typed: a redraw rebuilds the field from the store, so it shows the
            // stored count again and its saved text starts from that count
            edits.redraw();
        }
    }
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
    let (label, testid) = match count {
        Count::Placement => (tr("Placement"), "placement"),
        Count::Players => (tr("Players"), "players"),
    };
    let text = stored.map(|n| n.to_string()).unwrap_or_default();
    let saved = use_saved_text(
        text.clone(),
        str::trim,
        EventHandler::new(move |typed: String| save_count(&edits, &typed, count)),
    );
    rsx! {
        label { class: "field dense grow", "data-testid": testid,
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
        use_hook(move || save_count(&edits, text, Count::Placement));
        // how many redraws the save asked for: the screen rebuilds its fields from the store on each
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
            html.contains("data-testid=\"redraws\">1<"),
            "a redraw rebuilds the field: {html}"
        );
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
