/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:56.738257
+ Revised: 	2026/12/13 16:44:56.701861
*/

//! The event's header, edited in place (`ui/event_view.py`'s `_header`, `_standing_fields`, `_format_row`): name,
//! type and date, placement and players (not for unranked types), the set and whether you dropped, your leader with
//! the record and, while the event is played, which top it is on track for, notes, and the share button. Text fields save when they lose focus or on Enter, and only a change.

mod own_leader;
mod standing;

use dioxus::prelude::*;
use timtapper_events::{Event, EventChange, EventType};
use timtapper_i18n::{UNRANKED_EVENT_TYPES, event_type_label, projection_label};
use timtapper_ui_shared::{IconView, icons, use_appearance};

use self::{
    own_leader::OwnLeader,
    standing::{Format, Standing},
};
use crate::{edits::Edits, share::ShareButton};

/// The earliest day the date picker offers (the OPTCG's English release year).
const FIRST_DAY: &str = "2022-01-01";

/// The header for `event`.
#[component]
pub fn Header(event: Event, edits: Edits) -> Element {
    let appearance = use_appearance();
    let tr = |s: &str| appearance.tr(s);
    let ranked = !UNRANKED_EVENT_TYPES.contains(&event.event_type.key());
    let (e1, e2, e3, e4) = (edits.clone(), edits.clone(), edits.clone(), edits.clone());
    let (ev1, ev2, ev3, ev4) = (event.clone(), event.clone(), event.clone(), event.clone());
    let types = appearance.with_tr(|t| {
        EventType::ALL
            .iter()
            .map(|k| ((*k).to_owned(), event_type_label(t, k)))
            .collect::<Vec<_>>()
    });
    let last_day = last_pickable_day();
    rsx! {
        label { class: "field big", "data-testid": "name",
            span { class: "field-label", {tr("Event name")} }
            input {
                value: "{event.name}",
                "aria-label": tr("Event name"),
                onchange: move |e| {
                    if e.value().trim() != ev1.name {
                        e1.event(&EventChange { name: Some(e.value()), ..EventChange::default() });
                    }
                },
            }
        }
        div { class: "row",
            label { class: "field dense grow", "data-testid": "type",
                span { class: "field-label", {tr("Type")} }
                select {
                    "aria-label": tr("Type"),
                    onchange: move |e| {
                        if let Some(to) = EventType::from_key(&e.value()).filter(|t| *t != ev2.event_type) {
                            e2.event_type(&ev2, to);
                        }
                    },
                    for (key, label) in types {
                        option { value: "{key}", selected: key == event.event_type.key(), "{label}" }
                    }
                }
            }
            label { class: "outlined-button date", "data-testid": "date",
                IconView { icon: icons::CALENDAR_MONTH, size: 18.0 }
                input {
                    r#type: "date",
                    value: "{event.date}",
                    min: FIRST_DAY,
                    max: "{last_day}",
                    "aria-label": tr("Date"),
                    onchange: move |e| {
                        let day = e.value();
                        if !day.is_empty() {
                            e3.date(&ev3, &day);
                        }
                    },
                }
            }
        }
        if ranked {
            Standing { event: event.clone(), edits: edits.clone() }
        }
        Format { event: event.clone(), edits: edits.clone(), ranked }
        OwnLeader { event: event.clone(), edits: edits.clone() }
        // which top the Swiss record so far is on track for, while the event is being played
        if let Some(projection) = event.projection().filter(|_| ranked) {
            p { class: "text muted projection", "data-testid": "projection",
                {appearance.with_tr(|t| projection_label(t, projection))}
            }
        }
        label { class: "field notes", "data-testid": "notes",
            span { class: "field-label", {tr("Notes")} }
            textarea {
                rows: 1,
                value: "{event.notes}",
                "aria-label": tr("Notes"),
                onchange: move |e| {
                    if e.value() != ev4.notes {
                        e4.event(&EventChange { notes: Some(e.value()), ..EventChange::default() });
                    }
                },
            }
        }
        ShareButton { event: event.clone() }
    }
}

/// A year from today: the last day the date picker offers.
fn last_pickable_day() -> String {
    let today = timtapper_clock::today_local();
    let (year, rest) = today.split_at(4);
    year.parse::<u32>()
        .map_or(today.clone(), |y| format!("{}{rest}", y + 1))
}
