/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:57.018819
+ Revised: 	2026/12/23 02:48:30.342392
*/

//! An opened round's editors (the Python app's (1.5.0) `ui/event_view.py`'s `_round_tile` controls and
//! `_single_game_editors`): its kind and best of, a best of 1's game as three segmented choices, its notes, and
//! changing the opponent or deleting the round. The kind and the best of are radio choices (a tap on the picked one
//! does nothing); a best of 1's game's choices are toggles (a tap on the picked one clears it).

mod kind;
mod opponent_name;
mod segmented;
mod single_game;

use std::collections::BTreeSet;

use dioxus::prelude::*;
use timtapper_catalog::Leader;
use timtapper_events::{Kind, Round, RoundChange};
use timtapper_i18n::fill;
use timtapper_ui_shared::{
    Action, Appearance, IconView, PickRequest, Picker, Question, focus_test_id, icons, use_appearance, use_confirmer,
    use_picker,
};

use self::{kind::KindControls, opponent_name::OpponentNameField, single_game::SingleGame};
use crate::{edits::Edits, notes::NotesField, open_rounds::open_after_delete};

/// The test id of the control that adds a round: where the focus goes when a round is deleted.
const ADD_ROUND: &str = "add-round";

/// The editors of an opened round; `open` is the page's set of open rounds, which a deletion renumbers.
#[component]
pub fn RoundEditors(round: Round, edits: Edits, open: Signal<BTreeSet<u32>>) -> Element {
    let appearance = use_appearance();
    let is_bye = round.kind == Kind::Bye;
    let notes_edits = edits.clone();
    let round_no = round.round_no;
    rsx! {
        div { class: "round-editors",
            KindControls { round: round.clone(), edits: edits.clone() }
            if !is_bye && round.best_of == 1 {
                SingleGame { round: round.clone(), edits: edits.clone() }
            }
            if !is_bye {
                OpponentNameField { round: round.clone(), edits: edits.clone() }
            }
            NotesField {
                stored: round.notes.clone(),
                label: appearance.tr("Round notes"),
                testid: "round-notes",
                on_save: Callback::new(move |notes: String| notes_edits.round_notes(round_no, &notes)),
            }
            RoundActions { round, edits, open }
        }
    }
}

/// The round's actions: the opponent's change and the deletion (asked first).
#[component]
fn RoundActions(round: Round, edits: Edits, open: Signal<BTreeSet<u32>>) -> Element {
    let appearance = use_appearance();
    let picker = use_picker();
    let confirmer = use_confirmer();
    let tr = |s: &str| appearance.tr(s);
    let is_bye = round.kind == Kind::Bye;
    let round_no = round.round_no;
    let title = appearance.tr("Opponent's leader");
    let change_opponent = {
        let edits = edits.clone();
        move |_| open_opponent_picker(&edits, picker, title.clone(), round_no)
    };
    let delete = move |_| confirmer.ask(delete_question(&edits, open, round_no, appearance));
    rsx! {
        div { class: "round-actions", "data-testid": "round-actions",
            if !is_bye {
                button { class: "text-button", "data-testid": "change-opponent", onclick: change_opponent,
                    IconView { icon: icons::SWAP_HORIZ, size: 18.0 }
                    {tr("Change opponent")}
                }
            }
            button { class: "text-button danger", "data-testid": "delete-round", onclick: delete,
                IconView { icon: icons::DELETE_OUTLINE, size: 18.0 }
                {tr("Delete round")}
            }
        }
    }
}

/// Opens the leader picker for round `round_no`'s opponent: the pick is saved as it is made.
pub(crate) fn open_opponent_picker(edits: &Edits, picker: Picker, title: String, round_no: u32) {
    let edits = edits.clone();
    picker.open(PickRequest {
        title,
        scope: None,
        on_pick: Action::new(move |leader: Leader| {
            edits.round(
                round_no,
                &RoundChange {
                    opponent: Some(Some(leader.code)),
                    ..RoundChange::default()
                },
            );
        }),
    });
}

/// The question asked before round `round_no` is deleted; a yes deletes it.
fn delete_question(edits: &Edits, open: Signal<BTreeSet<u32>>, round_no: u32, appearance: Appearance) -> Question {
    let edits = edits.clone();
    Question {
        title: fill(&appearance.tr("Delete round {n}?"), &[("n", &round_no.to_string())]),
        body: appearance.tr("This round and its notes will be removed."),
        confirm: appearance.tr("Delete"),
        cancel: appearance.tr("Cancel"),
        on_yes: Action::new(move |()| delete_round(&edits, open, round_no)),
    }
}

/// Deletes round `round_no`. The store renumbers the later rounds, so the open set follows them down, and the focus,
/// which was on the deleted round's button, goes to the control that adds a round (a deleted control takes its focus
/// with it).
///
/// The answer can arrive after the page was redrawn or left (a dialog outlives a remount): its signals are then gone,
/// and the open set has nothing left to follow, so only the store's change and the focus are made.
fn delete_round(edits: &Edits, mut open: Signal<BTreeSet<u32>>, round_no: u32) {
    if edits.delete_round(round_no) {
        let shifted = open.try_peek().map(|current| open_after_delete(&current, round_no));
        if let (Ok(shifted), Ok(mut slot)) = (shifted, open.try_write()) {
            *slot = shifted;
        }
        focus_test_id(ADD_ROUND);
    }
}
