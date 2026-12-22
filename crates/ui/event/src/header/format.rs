/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 15:45:32.251305
+ Revised: 	2026/12/23 00:17:57.254259
*/

//! The event's set and whether you dropped (the Python app's (1.5.0) `ui/event_view.py`'s `_format_row`): the set list
//! and the dropped switch, saved on each change. Placement and players are in `standing.rs`.

use std::collections::BTreeMap;

use dioxus::prelude::*;
use timtapper_catalog::{Leader, set_codes};
use timtapper_events::{Event, EventChange};
use timtapper_ui_shared::{Dropdown, use_appearance, use_leaders};

use crate::edits::Edits;

/// The sets the set list offers: the catalogue's, and the event's own first when the catalogue no longer lists it. A
/// catalogue that can't be read is empty here: the shared catalogue logs that once per change, and the list then shows
/// just the event's own set.
fn set_choices(leaders: &BTreeMap<String, Leader>, event: &Event) -> Vec<String> {
    let mut codes = set_codes(&leaders.values().cloned().collect::<Vec<_>>());
    if let Some(code) = event.set_code.as_ref().filter(|c| !codes.contains(c)) {
        codes.insert(0, code.clone()); // a set the catalogue no longer lists still shows
    }
    codes
}

/// The set list: "Not noted" (no set, saved as none), then the sets.
fn set_options(tr: &impl Fn(&str) -> String, codes: Vec<String>) -> Vec<(String, String)> {
    std::iter::once((String::new(), tr("Not noted")))
        .chain(codes.into_iter().map(|code| (code.clone(), code)))
        .collect()
}

/// The set the event was played in and, where there are standings, whether you dropped.
#[component]
pub fn Format(event: Event, edits: Edits) -> Element {
    let appearance = use_appearance();
    let ranked = super::is_ranked(&event);
    let tr = |s: &str| appearance.tr(s);
    let codes = set_choices(&use_leaders(), &event);
    let (e1, e2) = (edits.clone(), edits);
    let dropped = event.dropped;
    rsx! {
        div { class: "row", "data-testid": "format",
            Dropdown { label: tr("Set"), value: event.set_code.clone().unwrap_or_default(), options: set_options(&tr, codes),
                testid: "set", class: "grow",
                on_change: move |v: String| {
                    let code = Some(v).filter(|c| !c.is_empty());
                    e1.event(&EventChange { set_code: Some(code), ..EventChange::default() });
                },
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
