/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:57.395089
+ Revised: 	2026/12/15 14:06:32.172897
*/

//! Placement and players, and the set and whether you dropped (`_standing_fields`, `_format_row`).

use dioxus::prelude::*;
use timtapper_catalog::set_codes;
use timtapper_events::{Event, EventChange, Refusal};
use timtapper_i18n::UNRANKED_EVENT_TYPES;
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

/// Saves a typed count: empty means unknown, and a number too big for any field is refused (the store never sees it).
fn save_count(edits: &Edits, text: &str, count: Count) {
    let text = text.trim();
    let number = if text.is_empty() {
        None
    } else if let Ok(n) = text.parse::<u32>() {
        Some(n)
    } else {
        edits.refuse(count.refusal());
        return;
    };
    edits.event(&count.change(number));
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
            input {
                r#type: "number",
                inputmode: "numeric",
                min: "1",
                value: "{text}",
                "aria-label": "{label}",
                oninput: move |e| saved.typing(e.value()),
                onchange: move |e| saved.keep(&e.value()),
            }
        }
    }
}

/// The sets the set list offers: the catalogue's, and the event's own first when the catalogue no longer lists it.
fn set_choices(edits: &Edits, event: &Event) -> Vec<String> {
    let mut codes = match edits.services.read(timtapper_catalog::LeaderStore::leaders) {
        Ok(leaders) => set_codes(&leaders),
        Err(e) => {
            // only logged: this renders on every redraw, so a notice here would repeat; the set list then shows
            // just the event's own set
            tracing::error!(error = %e, "sets unreadable, the set list shows only the event's own");
            Vec::new()
        }
    };
    if let Some(code) = event.set_code.as_ref().filter(|c| !codes.contains(c)) {
        codes.insert(0, code.clone()); // a set the catalogue no longer lists still shows
    }
    codes
}

/// The set the event was played in and, where there are standings, whether you dropped.
#[component]
pub fn Format(event: Event, edits: Edits) -> Element {
    let appearance = use_appearance();
    let ranked = !UNRANKED_EVENT_TYPES.contains(&event.event_type.key());
    let tr = |s: &str| appearance.tr(s);
    let codes = set_choices(&edits, &event);
    let (e1, e2) = (edits.clone(), edits);
    let dropped = event.dropped;
    rsx! {
        div { class: "row", "data-testid": "format",
            label { class: "field dense grow", "data-testid": "set",
                span { class: "field-label", {tr("Set")} }
                select {
                    "aria-label": tr("Set"),
                    onchange: move |e| {
                        let code = Some(e.value()).filter(|c| !c.is_empty());
                        e1.event(&EventChange { set_code: Some(code), ..EventChange::default() });
                    },
                    option { value: "", selected: event.set_code.is_none(), {tr("Not noted")} }
                    for code in codes {
                        option { value: "{code}", selected: event.set_code.as_ref() == Some(&code), "{code}" }
                    }
                }
            }
            if ranked {
                label { class: "switch", "data-testid": "dropped",
                    input { r#type: "checkbox", role: "switch", checked: dropped,
                        onchange: move |e| { e2.event(&EventChange { dropped: Some(e.checked()), ..EventChange::default() }); } }
                    span { class: "switch-track" }
                    {tr("Dropped")}
                }
            }
        }
    }
}
