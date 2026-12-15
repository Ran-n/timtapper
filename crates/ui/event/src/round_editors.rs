/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:57.018819
+ Revised: 	2026/12/15 13:00:49.645303
*/

//! An opened round's editors (`ui/event_view.py`'s `_round_tile` controls and `_single_game_editors`): its kind,
//! best of 1 or 3, a best of 1's game as three segmented choices, its notes, and changing the opponent or deleting
//! the round. A segment tapped again clears that choice.

use std::collections::BTreeSet;

use dioxus::prelude::*;
use timtapper_catalog::Leader;
use timtapper_events::{GameChange, GameResult, Kind, Round, RoundChange};
use timtapper_i18n::fill;
use timtapper_ui_shared::{
    Appearance, IconView, PickRequest, Picker, Question, focus_test_id, icons, use_appearance, use_confirmer,
    use_picker,
};

use crate::{edits::Edits, notes::NotesField, open_rounds::open_after_delete};

/// One choice of a segmented control.
#[derive(Clone, PartialEq)]
struct Segment {
    value: String,
    label: String,
}

/// Segments of which at most one is picked; picking the picked one again reports `None`.
#[component]
fn Segmented(
    segments: Vec<Segment>,
    picked: Option<String>,
    testid: String,
    on_pick: EventHandler<Option<String>>,
) -> Element {
    rsx! {
        div { class: "segmented", role: "radiogroup", "data-testid": "{testid}",
            for segment in segments {
                {
                    let selected = picked.as_ref() == Some(&segment.value);
                    let value = segment.value.clone();
                    rsx! {
                        button {
                            key: "{segment.value}",
                            class: if selected { "segment selected" } else { "segment" },
                            role: "radio",
                            "aria-checked": "{selected}",
                            onclick: move |_| on_pick.call((!selected).then(|| value.clone())),
                            "{segment.label}"
                        }
                    }
                }
            }
        }
    }
}

fn segments(pairs: &[(&str, String)]) -> Vec<Segment> {
    pairs
        .iter()
        .map(|(value, label)| Segment {
            value: (*value).to_owned(),
            label: label.clone(),
        })
        .collect()
}

fn tristate(value: Option<bool>, yes: &str, no: &str) -> Option<String> {
    value.map(|v| if v { yes } else { no }.to_owned())
}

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
            NotesField {
                stored: round.notes.clone(),
                label: appearance.tr("Round notes"),
                testid: "round-notes",
                on_save: move |notes: String| {
                    notes_edits.round(round_no, &RoundChange { notes: Some(notes), ..RoundChange::default() });
                },
            }
            RoundActions { round, edits, open }
        }
    }
}

/// The kind and the best of: a round's kind, and for a played round how many games it is.
#[component]
fn KindControls(round: Round, edits: Edits) -> Element {
    let appearance = use_appearance();
    let tr = |s: &str| appearance.tr(s);
    let is_bye = round.kind == Kind::Bye;
    let kinds = segments(&[("swiss", tr("Swiss")), ("top_cut", tr("Top cut")), ("bye", tr("Bye"))]);
    let best_ofs = segments(&[("1", tr("Best of 1")), ("3", tr("Best of 3"))]);
    let kind = KindChange {
        round: round.clone(),
        edits: edits.clone(),
        picker: use_picker(),
        title: tr("Opponent's leader"),
    };
    let best_round = round.clone();
    let set_best_of = move |value: Option<String>| {
        let Some(best_of) = value
            .and_then(|v| v.parse::<u8>().ok())
            .filter(|b| *b != best_round.best_of)
        else {
            return;
        };
        edits.cut_round(
            &best_round,
            best_of,
            RoundChange {
                best_of: Some(best_of),
                ..RoundChange::default()
            },
        );
    };
    rsx! {
        Segmented { segments: kinds, picked: Some(round.kind.key().to_owned()), testid: "kind", on_pick: move |v: Option<String>| kind.apply(v.as_deref()) }
        if !is_bye {
            Segmented { segments: best_ofs, picked: Some(round.best_of.to_string()), testid: "best-of", on_pick: set_best_of }
        }
    }
}

/// A round's kind changed by its segments: a bye becomes a played round only with an opponent (picked first, and a
/// dismissed picker leaves it a bye), and a played round that drops noted games asks before it does.
#[derive(Clone)]
struct KindChange {
    round: Round,
    edits: Edits,
    picker: Picker,
    /// The picker's title, translated.
    title: String,
}

impl KindChange {
    fn apply(&self, value: Option<&str>) {
        let Some(kind) = value.and_then(Kind::from_key).filter(|k| *k != self.round.kind) else {
            return;
        };
        if self.round.kind == Kind::Bye {
            self.pick_opponent(kind);
            return;
        }
        let keep = if kind == Kind::Bye { 0 } else { self.round.best_of };
        self.edits.cut_round(
            &self.round,
            keep,
            RoundChange {
                kind: Some(kind),
                ..RoundChange::default()
            },
        );
    }

    fn pick_opponent(&self, kind: Kind) {
        let (edits, round_no) = (self.edits.clone(), self.round.round_no);
        self.picker.open(PickRequest {
            title: self.title.clone(),
            on_pick: Callback::new(move |leader: Leader| {
                edits.round(
                    round_no,
                    &RoundChange {
                        kind: Some(kind),
                        opponent: Some(Some(leader.code)),
                        ..RoundChange::default()
                    },
                );
            }),
        });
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
fn open_opponent_picker(edits: &Edits, picker: Picker, title: String, round_no: u32) {
    let edits = edits.clone();
    picker.open(PickRequest {
        title,
        on_pick: Callback::new(move |leader: Leader| {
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
        on_yes: Callback::new(move |()| delete_round(&edits, open, round_no)),
    }
}

/// Deletes round `round_no`. The store renumbers the later rounds, so the open set follows them down, and the focus,
/// which was on the deleted round's button, goes to the control that adds a round (a deleted control takes its focus
/// with it).
fn delete_round(edits: &Edits, mut open: Signal<BTreeSet<u32>>, round_no: u32) {
    if edits.delete_round(round_no) {
        let shifted = open_after_delete(&open.peek(), round_no);
        open.set(shifted);
        focus_test_id(ADD_ROUND);
    }
}

/// A best of 1's game: the die (Swiss) or who chose (top cut), the turn order and the result.
#[component]
fn SingleGame(round: Round, edits: Edits) -> Element {
    let appearance = use_appearance();
    let tr = |s: &str| appearance.tr(s);
    let game = round.game(1);
    let round_no = round.round_no;
    let die = round.die_decided(1);
    let chooser = if die {
        segments(&[("won", tr("Won die roll")), ("lost", tr("Lost die roll"))])
    } else {
        segments(&[("won", tr("You chose turn")), ("lost", tr("They chose turn"))])
    };
    let save = move |edits: &Edits, change: GameChange| {
        edits.game(round_no, 1, &change);
    };
    let (e1, e2, e3) = (edits.clone(), edits.clone(), edits);
    rsx! {
        Segmented { segments: chooser, picked: tristate(game.chose_turn, "won", "lost"), testid: if die { "die" } else { "chooser" },
            on_pick: move |v: Option<String>| save(&e1, GameChange { chose_turn: Some(v.map(|v| v == "won")), ..GameChange::default() }) }
        Segmented { segments: segments(&[("1", tr("Went 1st")), ("2", tr("Went 2nd"))]), picked: tristate(game.went_first, "1", "2"), testid: "turn",
            on_pick: move |v: Option<String>| save(&e2, GameChange { went_first: Some(v.map(|v| v == "1")), ..GameChange::default() }) }
        Segmented { segments: segments(&[("W", tr("Win")), ("L", tr("Loss"))]), picked: game.result.map(|r| r.letter().to_owned()), testid: "result",
            on_pick: move |v: Option<String>| save(&e3, GameChange { result: Some(v.as_deref().and_then(GameResult::from_letter)), ..GameChange::default() }) }
    }
}
