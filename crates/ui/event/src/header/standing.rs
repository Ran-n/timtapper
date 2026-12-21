/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:57.395089
+ Revised: 	2026/12/21 15:20:56.553020
*/

//! Placement and players, typed in place (the Python app's (1.5.0) `ui/event_view.py`'s `_standing_fields`).

use dioxus::prelude::*;
use timtapper_events::{Event, EventChange, EventField, Refusal, StoreError};
use timtapper_ui_shared::{
    CountText, not_whole_count, read_count, store_error_sentence, use_appearance, use_saved_text,
};

use crate::{
    edits::{Edits, Field},
    tcg::{Provenance, TcgTag, event_field},
};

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
        count_text(stored)
    }
}

/// The text a count field shows for a stored count: the number, or nothing when it is unknown.
fn count_text(stored: Option<u32>) -> String {
    stored.map(|n| n.to_string()).unwrap_or_default()
}

/// Saves a typed count. Cleared means unknown; a number too big for any field is refused (the store never sees it);
/// an entry that is not a whole number is not saved; the store refuses a count it doesn't accept (a placement past the
/// players, say). Whether it was saved. A count that was not is put back in its field in place: the field is never
/// redrawn, so the focus stays where the person moved it.
fn save_count(edits: &Edits, text: &str, count: Count) -> bool {
    match read_count(text) {
        CountText::Cleared => edits.event_text(&count.change(None), count.testid(), |ev| count.text(ev)),
        CountText::Number(n) => edits.event_text(&count.change(Some(n)), count.testid(), |ev| count.text(ev)),
        CountText::TooBig => {
            let refusal = StoreError::Refused(count.refusal());
            let sentence = edits.appearance.with_tr(|tr| store_error_sentence(&refusal, tr));
            refuse_count(edits, count, sentence)
        }
        CountText::NotWhole => {
            tracing::warn!(event = edits.id, "a count that is not a whole number was not saved");
            let sentence = edits.appearance.with_tr(not_whole_count);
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
            CountField {
                count: Count::Placement,
                stored: event.placement,
                provenance: if event.placement.is_some() { event_field(&event, EventField::Placement) } else { Provenance::Own },
                edits: edits.clone(),
            }
            CountField {
                count: Count::Players,
                stored: event.players,
                provenance: if event.players.is_some() { event_field(&event, EventField::Players) } else { Provenance::Own },
                edits,
            }
        }
    }
}

/// One count typed in place, saved when it is left and when the screen goes away with it typed (the shared saver
/// keeps only a text that differs from the last one kept).
#[component]
fn CountField(count: Count, stored: Option<u32>, provenance: Provenance, edits: Edits) -> Element {
    let appearance = use_appearance();
    let tr = |s: &str| appearance.tr(s);
    let label = match count {
        Count::Placement => tr("Placement"),
        Count::Players => tr("Players"),
    };
    let text = count_text(stored);
    let saved = use_saved_text(
        text.clone(),
        str::trim,
        Callback::new(move |typed: String| save_count(&edits, &typed, count)),
    );
    rsx! {
        label { class: "field dense grow", "data-testid": count.testid(),
            span { class: "field-label", "{label}" }
            TcgTag { provenance }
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
mod tests;
