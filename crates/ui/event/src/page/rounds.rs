/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 14:06:27.249096
+ Revised: 	2026/12/22 17:06:11.820441
*/

//! The rounds of the event screen: each round's tile, and the buttons that add one (after picking the opponent) or a
//! bye, which a full event (at `ROUNDS_MAX` rounds) doesn't offer, and says why.

use std::collections::BTreeSet;

use dioxus::prelude::*;
use timtapper_catalog::Leader;
use timtapper_events::{Event, Kind, ROUNDS_MAX};
use timtapper_i18n::fill;
use timtapper_ui_shared::{
    Action, IconView, PickRequest, Picker, Section, icons, use_appearance, use_notifier, use_picker,
};

use crate::{cycles::next_kind, edits::Edits, round_tile::RoundTile};

/// The rounds, or a hint when there are none, and the buttons that add one.
#[component]
pub(super) fn Rounds(event: Event, edits: Edits, open: Signal<BTreeSet<u32>>) -> Element {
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
        if event.finished {
            Finished { edits: edits.clone() }
        } else {
            AddRound { kind: next_kind(&event), edits: edits.clone(), room: Room::of(event.rounds.len()) }
            FinishEvent { edits }
        }
    }
}

/// The button that finishes an event in progress: it takes no more rounds until it is reopened.
#[component]
fn FinishEvent(edits: Edits) -> Element {
    let appearance = use_appearance();
    let notifier = use_notifier();
    rsx! {
        div { class: "centered",
            button { class: "tonal-button", "data-testid": "finish-event",
                onclick: move |_| {
                    if edits.finish() {
                        notifier.info(appearance.tr("Event finished"));
                    }
                },
                {appearance.tr("Finish event")}
            }
        }
    }
}

/// A finished event's line: why no round can be added, and the button that reopens it.
#[component]
fn Finished(edits: Edits) -> Element {
    let appearance = use_appearance();
    rsx! {
        p { class: "text muted", "data-testid": "event-finished-line",
            {appearance.tr("This event is finished. Reopen it to add rounds.")}
        }
        div { class: "centered",
            button { class: "text-button", "data-testid": "reopen-event",
                onclick: move |_| edits.reopen(),
                {appearance.tr("Reopen")}
            }
        }
    }
}

/// Whether an event has room for another round: at [`ROUNDS_MAX`] rounds the store refuses one more.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Room {
    Free,
    Full,
}

impl Room {
    /// The room an event holding `rounds` rounds has.
    pub(super) fn of(rounds: usize) -> Self {
        if rounds >= ROUNDS_MAX { Self::Full } else { Self::Free }
    }
}

/// The element id of the hint that says why no round can be added.
const ROUNDS_FULL: &str = "rounds-full";

/// The buttons that add a round (after picking the opponent) or a bye. A full event offers neither, and says why. Their
/// limit is `aria-disabled` and dimmed, not `disabled`: a disabled button drops the focus a keyboard person is on, and a
/// tap at the limit does nothing.
#[component]
pub(super) fn AddRound(kind: Kind, edits: Edits, room: Room) -> Element {
    let appearance = use_appearance();
    let picker = use_picker();
    let full = room == Room::Full;
    let add_round = add_round_tap(&edits, picker, kind, appearance.tr("Opponent's leader"));
    let hint = fill(
        &appearance.tr("This event has {max} rounds, the most it can hold."),
        &[("max", &ROUNDS_MAX.to_string())],
    );
    rsx! {
        if full {
            p { class: "text muted", id: ROUNDS_FULL, "{hint}" }
        }
        button { class: if full { "outlined-button tall at-limit" } else { "outlined-button tall" },
            "data-testid": "add-round", "aria-disabled": "{full}",
            onclick: move |tap| if !full { add_round(tap) },
            "aria-describedby": full.then_some(ROUNDS_FULL),
            IconView { icon: icons::ADD, size: 18.0 }
            {appearance.tr("Add round")}
        }
        AddBye { edits, room }
    }
}

/// The tap on the add-round button: the opponent's picker opens, and the pick adds a round of `kind` against it.
fn add_round_tap(edits: &Edits, picker: Picker, kind: Kind, title: String) -> impl Fn(MouseEvent) + 'static {
    let edits = edits.clone();
    move |_| {
        let edits = edits.clone();
        picker.open(PickRequest {
            title: title.clone(),
            scope: None,
            on_pick: Action::new(move |leader: Leader| edits.add_round(kind, Some(leader.code))),
        });
    }
}

/// The button that adds a bye, a centred text button under the add-round one.
#[component]
fn AddBye(edits: Edits, room: Room) -> Element {
    let appearance = use_appearance();
    let full = room == Room::Full;
    rsx! {
        div { class: "centered",
            button { class: if full { "text-button at-limit" } else { "text-button" },
                "data-testid": "add-bye", "aria-disabled": "{full}",
                onclick: move |_| if !full { edits.add_round(Kind::Bye, None) },
                "aria-describedby": full.then_some(ROUNDS_FULL),
                IconView { icon: icons::FAST_FORWARD_OUTLINED, size: 18.0 }
                {appearance.tr("Add a bye")}
            }
        }
    }
}
