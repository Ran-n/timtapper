/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 14:06:27.249096
+ Revised: 	2026/12/15 15:01:53.695181
*/

//! The rounds of the event screen: each round's tile, and the buttons that add one (after picking the opponent) or a
//! bye, which a full event (at `ROUNDS_MAX` rounds) doesn't offer, and says why.

use std::collections::BTreeSet;

use dioxus::prelude::*;
use timtapper_catalog::Leader;
use timtapper_events::{Event, Kind, ROUNDS_MAX};
use timtapper_i18n::fill;
use timtapper_ui_shared::{Action, IconView, PickRequest, Section, icons, use_appearance, use_picker};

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
        AddRound { kind: next_kind(&event), edits: edits.clone(), room: Room::of(event.rounds.len()) }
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

/// The buttons that add a round (after picking the opponent) or a bye. A full event offers neither, and says why.
#[component]
pub(super) fn AddRound(kind: Kind, edits: Edits, room: Room) -> Element {
    let appearance = use_appearance();
    let picker = use_picker();
    let tr = |s: &str| appearance.tr(s);
    let full = room == Room::Full;
    let add_round = {
        let edits = edits.clone();
        move |_| {
            let edits = edits.clone();
            picker.open(PickRequest {
                title: appearance.tr("Opponent's leader"),
                on_pick: Action::new(move |leader: Leader| {
                    edits.add_round(kind, Some(leader.code));
                }),
            });
        }
    };
    let add_bye = move |_| {
        edits.add_round(Kind::Bye, None);
    };
    let hint = fill(
        &tr("This event has {max} rounds, the most it can hold."),
        &[("max", &ROUNDS_MAX.to_string())],
    );
    rsx! {
        if full {
            p { class: "text muted", id: ROUNDS_FULL, "{hint}" }
        }
        button { class: "outlined-button tall", "data-testid": "add-round", onclick: add_round, disabled: full,
            "aria-describedby": full.then_some(ROUNDS_FULL),
            IconView { icon: icons::ADD, size: 18.0 }
            {tr("Add round")}
        }
        div { class: "centered",
            button { class: "text-button", "data-testid": "add-bye", onclick: add_bye, disabled: full,
                "aria-describedby": full.then_some(ROUNDS_FULL),
                IconView { icon: icons::FAST_FORWARD_OUTLINED, size: 18.0 }
                {tr("Add a bye")}
            }
        }
    }
}
