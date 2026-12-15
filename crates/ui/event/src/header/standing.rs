/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:57.395089
+ Revised: 	2026/12/15 13:00:49.496715
*/

//! Placement and players, and the set and whether you dropped (`_standing_fields`, `_format_row`).

use dioxus::prelude::*;
use timtapper_catalog::set_codes;
use timtapper_events::{Event, EventChange, Refusal};
use timtapper_i18n::UNRANKED_EVENT_TYPES;
use timtapper_ui_shared::use_appearance;

use crate::edits::Edits;

/// One of the two counts typed in place.
#[derive(Clone, Copy)]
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

    /// This count out of the stored placement and players.
    fn stored(self, (placement, players): (Option<u32>, Option<u32>)) -> Option<u32> {
        match self {
            Self::Placement => placement,
            Self::Players => players,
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

/// Placement and players, typed in place; empty means unknown, a number too big for any field is refused, and an
/// unchanged one saves nothing.
#[component]
pub fn Standing(event: Event, edits: Edits) -> Element {
    let appearance = use_appearance();
    let tr = |s: &str| appearance.tr(s);
    // copied out, so the handler stays `Copy` for both fields
    let stored = (event.placement, event.players);
    let save = move |edits: Edits, text: String, field: Count| {
        let text = text.trim();
        let number = if text.is_empty() {
            None
        } else if let Ok(n) = text.parse::<u32>() {
            Some(n)
        } else {
            edits.refuse(field.refusal());
            return;
        };
        if number != field.stored(stored) {
            edits.event(&field.change(number));
        }
    };
    let (e1, e2) = (edits.clone(), edits);
    let placement = event.placement.map(|n| n.to_string()).unwrap_or_default();
    let players = event.players.map(|n| n.to_string()).unwrap_or_default();
    rsx! {
        div { class: "row", "data-testid": "standing",
            label { class: "field dense grow", "data-testid": "placement",
                span { class: "field-label", {tr("Placement")} }
                span { class: "muted", "#" }
                input { r#type: "number", inputmode: "numeric", min: "1", value: "{placement}", "aria-label": tr("Placement"),
                    onchange: move |e| save(e1.clone(), e.value(), Count::Placement) }
            }
            label { class: "field dense grow", "data-testid": "players",
                span { class: "field-label", {tr("Players")} }
                input { r#type: "number", inputmode: "numeric", min: "1", value: "{players}", "aria-label": tr("Players"),
                    onchange: move |e| save(e2.clone(), e.value(), Count::Players) }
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
