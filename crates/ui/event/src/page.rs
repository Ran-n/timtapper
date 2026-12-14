/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:56.924350
+ Revised: 	2026/12/14 20:45:41.208043
*/

//! The event's screen (`ui/app.py`'s `/event/<id>` view and `ui/event_view.py`'s `_controls`, `delete_event`): the
//! top bar with the way back and the ⋮ menu (delete the event), the header, the rounds, and the buttons that add a
//! round (after picking the opponent) or a bye. An id that names no event says so and returns to the list.

use std::collections::BTreeSet;

use dioxus::prelude::*;
use timtapper_catalog::Leader;
use timtapper_events::{Event, EventStore, Kind};
use timtapper_prefs::OPEN_ROUNDS;
use timtapper_ui_shared::{
    IconView, PickRequest, Question, Section, UpdateBanner, icons, use_appearance, use_confirmer, use_notifier,
    use_picker, use_services,
};

use crate::{
    edits::{Edits, next_kind},
    header::Header,
    round_tile::RoundTile,
};

/// The event page's stylesheet; the shell loads it up front, so the page never shows unstyled.
pub const EVENT_CSS: Asset = asset!("/assets/event.css");

/// The path of the events list, where leaving or deleting an event returns.
const EVENTS_PATH: &str = "/events";

/// Event `id`'s screen.
#[component]
pub fn EventPage(id: i64) -> Element {
    let appearance = use_appearance();
    let services = use_services();
    let notifier = use_notifier();
    let confirmer = use_confirmer();
    let open = use_signal(|| kept_open_rounds(services.settings.get(OPEN_ROUNDS).as_deref(), id));
    let settings = services.settings.clone();
    use_effect(move || {
        // the rounds opened on this event are remembered, beside those of the last events shown
        let kept = open_rounds_key(settings.get(OPEN_ROUNDS).as_deref(), id, &open.read());
        if let Err(e) = settings.set(OPEN_ROUNDS, &kept) {
            tracing::warn!(error = %e, "opened rounds not remembered");
        }
    });
    let mut menu = use_signal(|| false);
    let refusals = use_signal(|| 0_u32);
    let event = services.read(|store| store.event(id));
    let Ok(event) = event else {
        tracing::warn!(id, "route points at no event, back to the list");
        notifier.error(appearance.tr("That event no longer exists"));
        navigator().replace(EVENTS_PATH);
        return rsx! {};
    };
    let edits = Edits {
        id,
        services,
        appearance,
        notifier,
        confirmer,
        refusals,
    };
    let delete = {
        let edits = edits.clone();
        move |_| {
            menu.set(false);
            let edits = edits.clone();
            confirmer.ask(Question {
                title: appearance.tr("Delete this event?"),
                body: appearance.tr("The event and all its rounds will be removed. This can't be undone."),
                confirm: appearance.tr("Delete"),
                cancel: appearance.tr("Cancel"),
                on_yes: Callback::new(move |()| {
                    if edits.guard(|store| store.delete_event(id)) {
                        edits.notifier.info(edits.appearance.tr("Event deleted"));
                        navigator().replace(EVENTS_PATH);
                    }
                }),
            });
        }
    };
    rsx! {
        document::Stylesheet { href: EVENT_CSS }
        // the update banner and the title stay on top as the screen scrolls
        div { class: "top-area",
            UpdateBanner {}
            header { class: "top-bar",
                button { class: "icon-button", "aria-label": appearance.tr("Back"), "data-testid": "back", onclick: move |_| navigator().go_back(),
                    IconView { icon: icons::ARROW_BACK }
                }
                h1 { {appearance.tr("Event")} }
                button { class: "icon-button", "aria-label": appearance.tr("More options"), "data-testid": "event-menu", onclick: move |_| menu.toggle(),
                    IconView { icon: icons::MORE_VERT }
                }
                if menu() {
                    div { class: "menu", role: "menu",
                        button { class: "menu-item danger", role: "menuitem", "data-testid": "delete-event", onclick: delete,
                            IconView { icon: icons::DELETE_OUTLINE, size: 20.0, color: "var(--error)" }
                            {appearance.tr("Delete event")}
                        }
                    }
                }
            }
        }
        main { class: "screen event-screen",
            // keyed by the refusals: a refused edit rebuilds the fields, so they show what's stored
            for generation in [refusals()] {
                Header { key: "{generation}", event: event.clone(), edits: edits.clone() }
            }
            Rounds { event, edits, open }
        }
    }
}

/// The rounds, or a hint when there are none, and the buttons that add one.
#[component]
fn Rounds(event: Event, edits: Edits, open: Signal<BTreeSet<u32>>) -> Element {
    let appearance = use_appearance();
    let picker = use_picker();
    let tr = |s: &str| appearance.tr(s);
    let kind = next_kind(&event);
    let add_round = {
        let edits = edits.clone();
        move |_| {
            let edits = edits.clone();
            picker.open(PickRequest {
                title: appearance.tr("Opponent's leader"),
                on_pick: Callback::new(move |leader: Leader| {
                    edits.add_round(kind, Some(leader.code));
                }),
            });
        }
    };
    let add_bye = {
        let edits = edits.clone();
        move |_| {
            edits.add_round(Kind::Bye, None);
        }
    };
    rsx! {
        Section { title: tr("Rounds") }
        if event.rounds.is_empty() {
            p { class: "text", {tr("No rounds yet — add one when you sit down to play.")} }
        }
        for round in event.rounds.clone() {
            RoundTile { key: "{round.round_no}", round, edits: edits.clone(), open }
        }
        button { class: "outlined-button tall", "data-testid": "add-round", onclick: add_round,
            IconView { icon: icons::ADD, size: 18.0 }
            {tr("Add round")}
        }
        div { class: "centered",
            button { class: "text-button", "data-testid": "add-bye", onclick: add_bye,
                IconView { icon: icons::FAST_FORWARD_OUTLINED, size: 18.0 }
                {tr("Add a bye")}
            }
        }
    }
}

/// How many events' open rounds are kept: the most recently shown, so the setting never grows.
const KEPT_EVENTS: usize = 30;

/// Each event in `kept` (`"<event id>:<round>,<round>…;<event id>:…"`, the latest shown first) with its line.
fn kept_events(kept: Option<&str>) -> impl Iterator<Item = (i64, &str)> {
    kept.unwrap_or_default()
        .split(';')
        .filter_map(|entry| entry.split_once(':'))
        .filter_map(|(event, rounds)| Some((event.trim().parse().ok()?, rounds)))
}

/// The rounds kept open for event `id` in `kept`; none when it has none kept.
pub(crate) fn kept_open_rounds(kept: Option<&str>, id: i64) -> BTreeSet<u32> {
    kept_events(kept)
        .find(|(event, _)| *event == id)
        .map(|(_, rounds)| rounds.split(',').filter_map(|r| r.trim().parse().ok()).collect())
        .unwrap_or_default()
}

/// `kept` with event `id`'s `open` rounds first (none open: left out), the other events after it, up to
/// [`KEPT_EVENTS`].
pub(crate) fn open_rounds_key(kept: Option<&str>, id: i64, open: &BTreeSet<u32>) -> String {
    let rounds: Vec<String> = open.iter().map(u32::to_string).collect();
    let this = (!open.is_empty()).then(|| format!("{id}:{}", rounds.join(",")));
    let others = kept_events(kept)
        .filter(|(event, _)| *event != id)
        .map(|(event, rounds)| format!("{event}:{rounds}"));
    this.into_iter()
        .chain(others)
        .take(KEPT_EVENTS)
        .collect::<Vec<_>>()
        .join(";")
}

#[cfg(test)]
mod tests;
