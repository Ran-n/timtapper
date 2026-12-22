/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:56.738257
+ Revised: 	2026/12/22 19:47:45.768845
*/

//! The event's header, edited in place (the Python app's (1.5.0) `ui/event_view.py`'s `_header`, `_standing_fields`,
//! `_format_row`): name, type and date, placement and players (not for unranked types), the set and whether you
//! dropped, your leader with the record and, while the event is played, which top it is on track for, notes, and the
//! share button. Text fields save when they lose focus and when the screen goes away with them changed; only a changed
//! text is saved.

mod format;
mod own_leader;
mod projection;
mod standing;

use dioxus::prelude::*;
use timtapper_events::{Event, EventChange, EventField, EventType};
use timtapper_i18n::{UNRANKED_EVENT_TYPES, event_type_label};
use timtapper_ui_shared::{IconView, icons, use_appearance, use_saved_text, use_services, verbatim};

use self::{format::Format, own_leader::OwnLeader, projection::Projection, standing::Standing};
use crate::{
    edits::Edits,
    notes::NotesField,
    share::ShareButton,
    simulate_event::SimulateEvent,
    standings_section::StandingsSection,
    tcg::{Refreshed, TcgTag, event_field},
};

/// The earliest day the date picker offers (the OPTCG's English release year).
const FIRST_DAY: &str = "2022-01-01";

/// The header for `event`.
#[component]
pub fn Header(event: Event, edits: Edits) -> Element {
    let appearance = use_appearance();
    let ranked = is_ranked(&event);
    rsx! {
        NameTypeDate { event: event.clone(), edits: edits.clone() }
        if event.finished {
            span { class: "state-tag", "data-testid": "event-finished-tag", {appearance.tr("Finished")} }
        }
        if ranked {
            Standing { event: event.clone(), edits: edits.clone() }
        }
        Format { event: event.clone(), edits: edits.clone() }
        OwnLeader { event: event.clone(), edits: edits.clone() }
        if ranked && !event.finished {
            Projection { event: event.clone() }
        }
        if ranked {
            SimulateEvent { event: event.clone() }
        }
        Refreshed { refreshed_at: event.refreshed_at.clone() }
        if event.tcg_plus_event_id.is_some() {
            StandingsSection { event_id: event.id, rounds: event.rounds.len() }
        }
        NotesField {
            stored: event.notes.clone(),
            label: appearance.tr("Notes"),
            testid: "notes",
            on_save: {
                let edits = edits.clone();
                Callback::new(move |notes: String| {
                    edits.event_text(&EventChange { notes: Some(notes), ..EventChange::default() }, "notes", |ev| ev.notes.clone())
                })
            },
        }
        ShareButton { event: event.clone() }
    }
}

/// Whether `event`'s type has standings (the unranked types, a testing session, have none, and no placement).
#[must_use]
fn is_ranked(event: &Event) -> bool {
    !UNRANKED_EVENT_TYPES.contains(&event.event_type.key())
}

/// The name, the type and the date: changed in place, each on its own change.
#[component]
fn NameTypeDate(event: Event, edits: Edits) -> Element {
    rsx! {
        NameField { event: event.clone(), edits: edits.clone() }
        StoreField { event: event.clone(), edits: edits.clone() }
        TypeAndDate { event, edits }
    }
}

/// Where the event was held, saved when it is left changed. The suggestions are the stores already used, most used
/// first, so the local store is one tap; an imported event's store is TCG+'s until the person changes it.
#[component]
fn StoreField(event: Event, edits: Edits) -> Element {
    let appearance = use_appearance();
    let tr = |s: &str| appearance.tr(s);
    let services = use_services();
    let suggestions = services.read(timtapper_events::EventStore::stores_used);
    let suggestions = match suggestions {
        Ok(names) => names,
        Err(error) => {
            tracing::warn!(target: "timtapper::store", %error, "store suggestions not read");
            Vec::new()
        }
    };
    let saved = use_saved_text(
        event.store.clone(),
        str::trim,
        Callback::new(move |store: String| {
            edits.event_text(
                &EventChange {
                    store: Some(store),
                    ..EventChange::default()
                },
                "store",
                |ev| ev.store.clone(),
            )
        }),
    );
    rsx! {
        label { class: "field", "data-testid": "store",
            span { class: "field-label", {tr("Store")} }
            TcgTag { provenance: event_field(&event, EventField::Store) }
            input {
                list: "store-suggestions",
                value: "{event.store}",
                placeholder: tr("Add the store"),
                "aria-label": tr("Store"),
                oninput: move |e| saved.typing(e.value()),
                onchange: move |e| saved.keep(&e.value()),
            }
            datalist { id: "store-suggestions",
                for name in suggestions {
                    option { value: "{name}" }
                }
            }
        }
    }
}

/// The event's name, saved when it is left changed (or when the screen goes away with it changed).
#[component]
fn NameField(event: Event, edits: Edits) -> Element {
    let appearance = use_appearance();
    let tr = |s: &str| appearance.tr(s);
    let saved = use_saved_text(
        event.name.clone(),
        str::trim,
        Callback::new(move |name: String| {
            edits.event_text(
                &EventChange {
                    name: Some(name),
                    ..EventChange::default()
                },
                "name",
                |ev| ev.name.clone(),
            )
        }),
    );
    rsx! {
        label { class: "field big", "data-testid": "name",
            span { class: "field-label", {tr("Event name")} }
            TcgTag { provenance: event_field(&event, EventField::Name) }
            input {
                value: "{event.name}",
                "aria-label": tr("Event name"),
                oninput: move |e| saved.typing(e.value()),
                onchange: move |e| saved.keep(&e.value()),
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
            TcgTag { provenance: event_field(&event, EventField::EventType) }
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

/// The event's date, moved on a day picked (the picker offers a year from today at most). A day picked in the calendar
/// (Android's date dialog, a browser's popup) is whole and is saved at once: the field keeps the focus after it, and
/// the app may be closed before it is left. A date typed with keys is saved when the person leaves the field or
/// presses Enter, not on each change: a year typed digit by digit passes through years the date may not have
/// ("0002"), which would be refused mid-typing.
#[component]
fn DateField(event: Event, edits: Edits) -> Element {
    let appearance = use_appearance();
    let tr = |s: &str| appearance.tr(s);
    let last_day = last_pickable_day();
    let on_save = {
        let edits = edits.clone();
        Callback::new(move |day: String| edits.date_typed(&day))
    };
    let saved = use_saved_text(event.date.clone(), verbatim, on_save);
    // whether a key was pressed in the field since it was last saved or left; only the handlers read it
    let mut by_keys = use_signal(|| false);
    rsx! {
        label { class: "outlined-button date", "data-testid": "date",
            IconView { icon: icons::CALENDAR_MONTH, size: 18.0 }
            TcgTag { provenance: event_field(&event, EventField::Date) }
            input {
                r#type: "date",
                value: "{event.date}",
                min: FIRST_DAY,
                max: "{last_day}",
                "aria-label": tr("Date"),
                oninput: move |e| saved.typing(e.value()),
                onchange: move |_| {
                    if !*by_keys.peek() {
                        saved.leave();
                    }
                },
                onblur: move |_| {
                    by_keys.set(false);
                    saved.leave();
                },
                // the calendar opens with a press on the field: what is picked after it is whole, whatever was typed before
                onpointerdown: move |_| by_keys.set(false),
                onkeydown: move |e| {
                    let done = e.key() == Key::Enter;
                    by_keys.set(!done);
                    if done {
                        saved.leave();
                    }
                },
            }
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
