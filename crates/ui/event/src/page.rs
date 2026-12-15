/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:56.924350
+ Revised: 	2026/12/15 13:00:49.586355
*/

//! The event's screen (`ui/app.py`'s `/event/<id>` view and `ui/event_view.py`'s `_controls`, `delete_event`): the
//! top bar with the way back and the ⋮ menu (delete the event), the header, the rounds, and the buttons that add a
//! round (after picking the opponent) or a bye. An id that names no event says so and returns to the list.

use std::collections::BTreeSet;

use dioxus::prelude::*;
use timtapper_catalog::Leader;
use timtapper_events::{Event, EventStore, Kind, Refusal, StoreError};
use timtapper_prefs::OPEN_ROUNDS;
use timtapper_ui_shared::{
    IconView, PickRequest, Question, Section, Services, UpdateBanner, focus_into, handle_key, icons,
    read_error_sentence, remember_setting, restore_focus, use_appearance, use_confirmer, use_notifier, use_picker,
    use_services,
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

/// The ⋮ menu's panel and its button, where the focus goes and comes back to.
const MENU: &str = "event-menu";
const MENU_BUTTON: &str = "event-menu-button";

/// Event `id`'s screen. `on_back` is the Back arrow's action: the workspace's, which knows the screen before this one.
#[component]
pub fn EventPage(id: i64, on_back: Callback<()>) -> Element {
    let services = use_services();
    let open = use_remembered_rounds(id);
    let menu = use_signal(|| false);
    let refusals = use_signal(|| 0_u32);
    let attempt = use_signal(|| 0_u32);
    let edits = page_edits(id, services.clone(), refusals);
    // a retry reads the store again: the read changes nothing, so trying again is safe
    let _ = attempt();
    let event = services.read(|store| store.event(id));
    use_missing_redirect(id, &event);
    let event = match event {
        Ok(event) => event,
        Err(error) if is_missing(&error) => return rsx! {},
        Err(error) => {
            let sentence = edits.appearance.with_tr(|t| read_error_sentence(&error, t));
            return rsx! { ReadFailure { sentence, on_back, attempt } };
        }
    };
    rsx! {
        document::Stylesheet { href: EVENT_CSS }
        // the update banner and the title stay on top as the screen scrolls
        div { class: "top-area",
            UpdateBanner {}
            TopBar { on_back, menu, edits: edits.clone() }
        }
        main { class: "screen",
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

/// What the screen changes with, for event `id`.
pub(crate) fn page_edits(id: i64, services: Services, refusals: Signal<u32>) -> Edits {
    Edits {
        id,
        services,
        appearance: use_appearance(),
        notifier: use_notifier(),
        confirmer: use_confirmer(),
        refusals,
    }
}

/// Whether `error` says the event is gone. Only that sends the person back to the list: any other failure is the
/// store's, and the screen says so.
fn is_missing(error: &StoreError) -> bool {
    matches!(error, StoreError::Refused(Refusal::EventNotFound(_)))
}

/// An event the store couldn't read: why, in words, with a way back and a try-again (a read changes nothing).
#[component]
fn ReadFailure(sentence: String, on_back: Callback<()>, attempt: Signal<u32>) -> Element {
    let appearance = use_appearance();
    let tr = |s: &str| appearance.tr(s);
    rsx! {
        header { class: "top-bar",
            button { class: "icon-button", "aria-label": tr("Back"), "data-testid": "back", onclick: move |_| on_back.call(()),
                IconView { icon: icons::ARROW_BACK }
            }
            h1 { {tr("Event")} }
        }
        main { class: "screen",
            p { class: "text error", role: "alert", "data-testid": "read-error", "{sentence}" }
            button { class: "outlined-button", "data-testid": "retry",
                onclick: move |_| {
                    let mut attempt = attempt;
                    attempt += 1;
                },
                {tr("Try again")}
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
fn use_missing_redirect(id: i64, event: &Result<Event, StoreError>) {
    let missing = matches!(event, Err(error) if is_missing(error));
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

/// Asks before deleting event `id`; a yes deletes it and leaves for the list.
fn ask_delete(edits: &Edits, id: i64) {
    let appearance = edits.appearance;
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
fn TopBar(on_back: Callback<()>, menu: Signal<bool>, edits: Edits) -> Element {
    let appearance = use_appearance();
    let mut menu = menu;
    let id = edits.id;
    let on_delete = Callback::new(move |()| {
        menu.set(false);
        ask_delete(&edits, id);
    });
    rsx! {
        header { class: "top-bar",
            button { class: "icon-button", "aria-label": appearance.tr("Back"), "data-testid": "back", onclick: move |_| on_back.call(()),
                IconView { icon: icons::ARROW_BACK }
            }
            h1 { {appearance.tr("Event")} }
            button { class: "icon-button", id: MENU_BUTTON, "aria-label": appearance.tr("More options"), "data-testid": "event-menu",
                "aria-haspopup": "menu", "aria-expanded": "{menu()}", onclick: move |_| menu.toggle(),
                IconView { icon: icons::MORE_VERT }
            }
            if menu() {
                OptionsMenu { menu, on_delete }
            }
        }
    }
}

/// The ⋮ menu: a tap outside it closes it, Escape closes it, and it takes the focus when it opens and gives it back to
/// the ⋮ button when it closes (`overlay.rs`, as the leader sheet does).
#[component]
fn OptionsMenu(menu: Signal<bool>, on_delete: Callback<()>) -> Element {
    let appearance = use_appearance();
    let mut menu = menu;
    use_drop(|| restore_focus(MENU));
    rsx! {
        // a tap anywhere outside the menu closes it
        div { class: "menu-scrim", onclick: move |_| menu.set(false) }
        div { class: "menu", id: MENU, role: "menu", onmounted: move |_| focus_into(MENU),
            onkeydown: move |e| handle_key(&e, MENU, || menu.set(false)),
            button { class: "menu-item danger", role: "menuitem", "data-testid": "delete-event", onclick: move |_| on_delete.call(()),
                IconView { icon: icons::DELETE_OUTLINE, size: 20.0, color: "var(--error)" }
                {appearance.tr("Delete event")}
            }
        }
    }
}

/// The rounds, or a hint when there are none, and the buttons that add one.
#[component]
fn Rounds(event: Event, edits: Edits, open: Signal<BTreeSet<u32>>) -> Element {
    let appearance = use_appearance();
    let tr = |s: &str| appearance.tr(s);
    rsx! {
        Section { title: tr("Rounds") }
        if event.rounds.is_empty() {
            p { class: "text", {tr("No rounds yet — add one when you sit down to play.")} }
        }
        for round in event.rounds.clone() {
            RoundTile { key: "{round.round_no}", round, edits: edits.clone(), open }
        }
        AddRound { kind: next_kind(&event), edits: edits.clone() }
    }
}

/// The buttons that add a round (after picking the opponent) or a bye.
#[component]
fn AddRound(kind: Kind, edits: Edits) -> Element {
    let appearance = use_appearance();
    let picker = use_picker();
    let tr = |s: &str| appearance.tr(s);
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
    let add_bye = move |_| {
        edits.add_round(Kind::Bye, None);
    };
    rsx! {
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
