/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:56.924350
+ Revised: 	2026/12/15 11:21:00.186723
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
    IconView, PickRequest, Question, Section, UpdateBanner, icons, remember_setting, use_appearance, use_confirmer,
    use_notifier, use_picker, use_services,
};

use crate::{
    cycles::next_kind,
    edits::Edits,
    header::Header,
    open_rounds::{kept_open_rounds, open_rounds_key},
    round_tile::RoundTile,
};

/// The event page's stylesheet; the shell loads it up front, so the page never shows unstyled.
pub const EVENT_CSS: Asset = asset!("/assets/event.css");

/// The path of the events list, where leaving or deleting an event returns.
const EVENTS_PATH: &str = "/events";

/// Event `id`'s screen. `on_back` is the Back arrow's action: the workspace's, which knows the screen before this one.
#[component]
pub fn EventPage(id: i64, on_back: Callback<()>) -> Element {
    let services = use_services();
    let open = use_remembered_rounds(id);
    let mut menu = use_signal(|| false);
    let refusals = use_signal(|| 0_u32);
    let event = services.read(|store| store.event(id));
    use_missing_redirect(id, &event);
    let Ok(event) = event else {
        return rsx! {};
    };
    let edits = Edits {
        id,
        services,
        appearance: use_appearance(),
        notifier: use_notifier(),
        confirmer: use_confirmer(),
        refusals,
    };
    let delete = {
        let edits = edits.clone();
        move |()| {
            menu.set(false);
            ask_delete(&edits);
        }
    };
    rsx! {
        document::Stylesheet { href: EVENT_CSS }
        // the update banner and the title stay on top as the screen scrolls
        div { class: "top-area",
            UpdateBanner {}
            TopBar { on_back, menu, on_delete: Callback::new(delete) }
        }
        main { class: "screen event-screen",
            // keyed by the refusals: a refused edit rebuilds the fields (the header's and the rounds'), so they show
            // what's stored; the rounds open stay in `open`, which lives on the page
            for generation in [refusals()] {
                Header { key: "{generation}", event: event.clone(), edits: edits.clone() }
            }
            for generation in [refusals()] {
                Rounds { key: "{generation}", event: event.clone(), edits: edits.clone(), open }
            }
        }
    }
}

/// The rounds open on event `id`, remembered beside those of the last events shown.
fn use_remembered_rounds(id: i64) -> Signal<BTreeSet<u32>> {
    let services = use_services();
    let open = use_signal(|| kept_open_rounds(services.settings.get(OPEN_ROUNDS).as_deref(), id));
    let settings = services.settings.clone();
    use_effect(move || {
        let kept = open_rounds_key(settings.get(OPEN_ROUNDS).as_deref(), id, &open.read());
        remember_setting(settings.as_ref(), OPEN_ROUNDS, &kept);
    });
    open
}

/// An id that names no event goes back to the list, once, and says so; a redirect is a navigation, so it is not
/// made on every render.
fn use_missing_redirect<T, E>(id: i64, event: &Result<T, E>) {
    let missing = event.is_err();
    let appearance = use_appearance();
    let notifier = use_notifier();
    use_effect(use_reactive!(|missing| {
        if missing {
            tracing::warn!(id, "route points at no event, back to the list");
            notifier.error(appearance.tr("That event no longer exists"));
            navigator().replace(EVENTS_PATH);
        }
    }));
}

/// Asks before deleting the event; a yes deletes it and leaves for the list.
fn ask_delete(edits: &Edits) {
    let (id, appearance) = (edits.id, edits.appearance);
    let yes = edits.clone();
    edits.confirmer.ask(Question {
        title: appearance.tr("Delete this event?"),
        body: appearance.tr("The event and all its rounds will be removed. This can't be undone."),
        confirm: appearance.tr("Delete"),
        cancel: appearance.tr("Cancel"),
        on_yes: Callback::new(move |()| {
            if yes.guard(|store| store.delete_event(id)) {
                yes.notifier.info(yes.appearance.tr("Event deleted"));
                navigator().replace(EVENTS_PATH);
            }
        }),
    });
}

/// The top bar: the way back, the title and the ⋮ menu, which holds the delete.
#[component]
fn TopBar(on_back: Callback<()>, menu: Signal<bool>, on_delete: Callback<()>) -> Element {
    let appearance = use_appearance();
    let mut menu = menu;
    rsx! {
        header { class: "top-bar",
            button { class: "icon-button", "aria-label": appearance.tr("Back"), "data-testid": "back", onclick: move |_| on_back.call(()),
                IconView { icon: icons::ARROW_BACK }
            }
            h1 { {appearance.tr("Event")} }
            button { class: "icon-button", "aria-label": appearance.tr("More options"), "data-testid": "event-menu", onclick: move |_| menu.toggle(),
                IconView { icon: icons::MORE_VERT }
            }
            if menu() {
                // a tap anywhere outside the menu closes it
                div { class: "menu-scrim", onclick: move |_| menu.set(false) }
                div { class: "menu", role: "menu",
                    button { class: "menu-item danger", role: "menuitem", "data-testid": "delete-event", onclick: move |_| on_delete.call(()),
                        IconView { icon: icons::DELETE_OUTLINE, size: 20.0, color: "var(--error)" }
                        {appearance.tr("Delete event")}
                    }
                }
            }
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

#[cfg(test)]
mod tests;
