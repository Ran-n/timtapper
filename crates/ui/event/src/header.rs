/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:56.738257
+ Revised: 	2026/12/15 13:00:49.466907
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
use crate::{edits::Edits, notes::NotesField, share::ShareButton};

/// The earliest day the date picker offers (the OPTCG's English release year).
const FIRST_DAY: &str = "2022-01-01";

/// The header for `event`.
#[component]
pub fn Header(event: Event, edits: Edits) -> Element {
    let appearance = use_appearance();
    let ranked = !UNRANKED_EVENT_TYPES.contains(&event.event_type.key());
    rsx! {
        NameTypeDate { event: event.clone(), edits: edits.clone() }
        if ranked {
            Standing { event: event.clone(), edits: edits.clone() }
        }
        Format { event: event.clone(), edits: edits.clone() }
        OwnLeader { event: event.clone(), edits: edits.clone() }
        if ranked {
            Projection { event: event.clone() }
        }
        NotesField {
            stored: event.notes.clone(),
            label: appearance.tr("Notes"),
            testid: "notes",
            on_save: {
                let edits = edits.clone();
                move |notes: String| edits.event(&EventChange { notes: Some(notes), ..EventChange::default() })
            },
        }
        ShareButton { event: event.clone() }
    }
}

/// The name, the type and the date: changed in place, each on its own change.
#[component]
fn NameTypeDate(event: Event, edits: Edits) -> Element {
    rsx! {
        NameField { event: event.clone(), edits: edits.clone() }
        TypeAndDate { event, edits }
    }
}

/// The event's name, saved when it is left changed.
#[component]
fn NameField(event: Event, edits: Edits) -> Element {
    let appearance = use_appearance();
    let tr = |s: &str| appearance.tr(s);
    let stored = event.name.clone();
    rsx! {
        label { class: "field big", "data-testid": "name",
            span { class: "field-label", {tr("Event name")} }
            input {
                value: "{event.name}",
                "aria-label": tr("Event name"),
                onchange: move |e| {
                    if e.value().trim() != stored {
                        edits.event(&EventChange { name: Some(e.value()), ..EventChange::default() });
                    }
                },
            }
        }
    }
}

/// The type and the date, in one row.
#[component]
fn TypeAndDate(event: Event, edits: Edits) -> Element {
    rsx! {
        div { class: "row",
            TypeField { event: event.clone(), edits: edits.clone() }
            DateField { event, edits }
        }
    }
}

/// The event's type, changed on its choice.
#[component]
fn TypeField(event: Event, edits: Edits) -> Element {
    let appearance = use_appearance();
    let tr = |s: &str| appearance.tr(s);
    let types = appearance.with_tr(|t| {
        EventType::ALL
            .iter()
            .map(|k| ((*k).to_owned(), event_type_label(t, k)))
            .collect::<Vec<_>>()
    });
    let current = event.event_type;
    rsx! {
        label { class: "field dense grow", "data-testid": "type",
            span { class: "field-label", {tr("Type")} }
            select {
                "aria-label": tr("Type"),
                onchange: move |e| {
                    if let Some(to) = EventType::from_key(&e.value()).filter(|t| *t != current) {
                        edits.event_type(&event, to);
                    }
                },
                for (key, label) in types {
                    option { value: "{key}", selected: key == current.key(), "{label}" }
                }
            }
        }
    }
}

/// The event's date, moved on a day picked (the picker offers a year from today at most).
#[component]
fn DateField(event: Event, edits: Edits) -> Element {
    let appearance = use_appearance();
    let tr = |s: &str| appearance.tr(s);
    let last_day = last_pickable_day();
    rsx! {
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
                        edits.date(&event, &day);
                    }
                },
            }
        }
    }
}

/// While the event is played, which top the Swiss record so far is on track for.
#[component]
fn Projection(event: Event) -> Element {
    let appearance = use_appearance();
    let Some(projection) = event.projection() else {
        return rsx! {};
    };
    rsx! {
        p { class: "text muted projection", "data-testid": "projection",
            {appearance.with_tr(|t| projection_label(t, projection))}
        }
    }
}

/// A year from today: the last day the date picker offers.
fn last_pickable_day() -> String {
    let today = timtapper_clock::today_local();
    let (year, rest) = today.split_at(4);
    year.parse::<u32>()
        .map_or(today.clone(), |y| format!("{}{rest}", y + 1))
}
