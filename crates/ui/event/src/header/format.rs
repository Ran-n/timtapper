/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 15:45:32.251305
+ Revised: 	2026/12/15 15:45:59.337800
*/

//! The event's set and whether you dropped (the Python app's (1.5.0) `ui/event_view.py`'s `_format_row`): the set list
//! and the dropped switch, saved on each change. Placement and players are in `standing.rs`.

use dioxus::prelude::*;
use timtapper_catalog::set_codes;
use timtapper_events::{Event, EventChange};
use timtapper_i18n::UNRANKED_EVENT_TYPES;
use timtapper_ui_shared::use_appearance;

use crate::edits::Edits;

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
