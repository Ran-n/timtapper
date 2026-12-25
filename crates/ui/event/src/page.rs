/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:56.924350
+ Revised: 	2026/12/25 17:59:59.992307
*/

//! The event's screen (the Python app's (1.5.0) `ui/app.py`'s `/event/<id>` view and the Python app's (1.5.0)
//! `ui/event_view.py`'s `_controls`, `delete_event`): the top bar with the way back and the ⋮ menu (delete the event),
//! the header, the rounds, and the buttons that add a round (after picking the opponent) or a bye. An id that names no
//! event says so and returns to the list.

use std::collections::BTreeSet;
use std::rc::Rc;

mod merged;
mod rounds;
#[cfg(test)]
mod unreadable_tests;

use dioxus::{
    prelude::*,
    router::{NavigationTarget, Navigator},
};
use timtapper_events::{Event, EventStore, Refusal, Source, StoreError};
use timtapper_prefs::OPEN_ROUNDS;
use timtapper_ui_shared::{
    Action, BackBar, FailureOnce, IconView, Question, ReadError, Services, StaleBanner, UpdateBanner, focus_into,
    handle_key, icons, read_error_sentence, remember_setting, restore_focus, use_appearance, use_confirmer,
    use_history, use_notifier, use_services,
};
use timtapper_ui_tcg_plus::MergeCopyPanel;

use self::merged::{UndoMergeBar, landed_on};
use self::rounds::Rounds;
use crate::{
    edits::Edits,
    header::Header,
    open_rounds::{kept_open_rounds, open_rounds_key},
};

/// The event page's stylesheet; the shell loads it up front, so the page never shows unstyled.
pub const EVENT_CSS: Asset = asset!("/assets/event.css");

/// The path of the events list, where leaving or deleting an event returns.
const EVENTS_PATH: &str = "/events";

/// The ⋮ menu's panel and its button, where the focus goes and comes back to.
const MENU: &str = "event-menu";
const MENU_BUTTON: &str = "event-menu-button";

/// Event `id`'s screen. `on_back` is the Back arrow's action: the workspace's, which knows the screen before this one.
/// `menu` is the ⋮ menu's open state, kept by the route, so that a press of back closes an open menu first. `merged` is
/// the event a menu merge last landed on, kept by the route (it outlives this page's id): its Undo shows on that page.
#[component]
pub fn EventPage(id: i64, on_back: Callback<()>, menu: Signal<bool>, merged: Signal<Option<i64>>) -> Element {
    let services = use_services();
    let open = use_remembered_rounds(id);
    // read once for the page: the tops and every round's head look into it
    let history = use_history();
    use_context_provider(|| history);
    let merging = use_signal(|| false);
    let refusals = use_signal(|| 0_u32);
    let attempt = use_signal(|| 0_u32);
    // the last failed read logged: a screen that keeps failing draws again on every write, and logs it once
    let failures: Rc<FailureOnce> = use_hook(Rc::default);
    let edits = page_edits(id, services.clone(), refusals);
    // a retry reads the store again: the read changes nothing, so trying again is safe
    let _ = attempt();
    let event = services.read(|store| store.event(id));
    use_missing_redirect(id, &event);
    if let Some(error) = failures.record(&event).filter(|e| !is_missing(e)) {
        tracing::error!(event = id, error = %error, "event unreadable");
    }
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
            StaleBanner {}
            TopBar { on_back, menu, merge: merge_item(&event, menu, merging), edits: edits.clone() }
        }
        main { class: "screen",
            if merging() {
                MergeCopyPanel { imported_id: id, on_done: landed_on(merging, merged, navigator()) }
            }
            if merged() == Some(id) {
                UndoMergeBar { merged }
            }
            // keyed by the refusals: a refused edit of a control that isn't a typed field (a type, a kind, a game, an
            // opponent, a deletion) rebuilds the fields (the header's and the rounds'), so they show what's stored. A
            // refused typed field (the name, the notes, the counts, the date, a round's notes) is put back in its field in
            // place instead (`edits.rs`'s `restore_field`), so focus stays where it was. The rounds open stay in `open`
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

/// An event the store couldn't read: why, in words, with a way back and a try-again (a read changes nothing). The log
/// line is written by `EventPage`, once per failure.
#[component]
fn ReadFailure(sentence: String, on_back: Callback<()>, attempt: Signal<u32>) -> Element {
    let appearance = use_appearance();
    let tr = |s: &str| appearance.tr(s);
    rsx! {
        // the banners stay on top here too, as on every screen with a title bar
        div { class: "top-area",
            UpdateBanner {}
            StaleBanner {}
            BackBar { title: tr("Event"), on_back, children: rsx! {} }
        }
        main { class: "screen",
            ReadError { sentence }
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

/// Asks before deleting event `id`; a yes deletes it and leaves for the list. `leave` is the navigator taken on the
/// event's screen: the answer arrives from the confirm dialog, outside the router, where no navigator can be found.
fn ask_delete(edits: &Edits, id: i64, leave: Navigator) {
    let appearance = edits.appearance;
    let yes = edits.clone();
    edits.confirmer.ask(Question {
        title: appearance.tr("Delete this event?"),
        body: appearance.tr("The event and all its rounds will be removed. This can't be undone."),
        confirm: appearance.tr("Delete"),
        cancel: appearance.tr("Cancel"),
        on_yes: Action::new(move |()| {
            if yes.guard(|store| store.delete_event(id)) {
                crate::header::forget_rounds(yes.services.settings.as_ref(), id);
                yes.notifier.info(yes.appearance.tr("Event deleted"));
                // named as a screen of the app: a bare path is looked up in the scope's router, and the dialog has none,
                // so it would be taken for another site and the app would show the router's failure page
                leave.replace(NavigationTarget::Internal(EVENTS_PATH.to_owned()));
            }
        }),
    });
}

/// The menu's merge entry for an event gathered from TCG+: opens the panel under the top bar (item 49). `None` for an
/// event the person typed, which has nothing to merge into a hand-made one.
fn merge_item(event: &Event, menu: Signal<bool>, merging: Signal<bool>) -> Option<Callback<()>> {
    (event.source == Source::TcgPlus).then(|| {
        Callback::new(move |()| {
            let mut menu = menu;
            let mut merging = merging;
            menu.set(false);
            merging.set(true);
        })
    })
}

/// The top bar: the way back, the title and the ⋮ menu, which holds the delete and the merge.
#[component]
fn TopBar(on_back: Callback<()>, menu: Signal<bool>, merge: Option<Callback<()>>, edits: Edits) -> Element {
    let appearance = use_appearance();
    let mut menu = menu;
    let id = edits.id;
    let on_delete = Callback::new(move |()| {
        menu.set(false);
        // taken here, in the menu's own scope under the router: the answer runs outside it
        ask_delete(&edits, id, navigator());
    });
    rsx! {
        BackBar { title: appearance.tr("Event"), on_back,
            children: rsx! {
                button { class: "icon-button", id: MENU_BUTTON, "aria-label": appearance.tr("More options"), "data-testid": "event-menu",
                    "aria-haspopup": "menu", "aria-expanded": "{menu()}", onclick: move |_| menu.toggle(),
                    IconView { icon: icons::MORE_VERT }
                }
                if menu() {
                    OptionsMenu { menu, on_delete, on_merge: merge }
                }
            },
        }
    }
}

/// The ⋮ menu: a tap outside it closes it, Escape closes it, and it takes the focus when it opens and gives it back to
/// the ⋮ button when it closes (`overlay.rs`, as the leader sheet does).
#[component]
fn OptionsMenu(menu: Signal<bool>, on_delete: Callback<()>, on_merge: Option<Callback<()>>) -> Element {
    let appearance = use_appearance();
    let mut menu = menu;
    use_drop(|| restore_focus(MENU));
    rsx! {
        // a tap anywhere outside the menu closes it
        div { class: "menu-scrim", onclick: move |_| menu.set(false) }
        div { class: "menu", id: MENU, role: "menu", onmounted: move |_| focus_into(MENU),
            onkeydown: move |e| handle_key(&e, MENU, || menu.set(false)),
            if let Some(merge) = on_merge {
                button { class: "menu-item", role: "menuitem", "data-testid": "event-merge-by-hand", onclick: move |_| merge.call(()),
                    {appearance.tr("Merge with an event I added by hand…")}
                }
            }
            button { class: "menu-item danger", role: "menuitem", "data-testid": "delete-event", onclick: move |_| on_delete.call(()),
                IconView { icon: icons::DELETE_OUTLINE, size: 20.0, color: "var(--error)" }
                {appearance.tr("Delete event")}
            }
        }
    }
}

#[cfg(test)]
mod tests;
