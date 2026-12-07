/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:57.018819
+ Revised: 	2026/12/06 01:18:12.882697
*/

//! An opened round's editors (`ui/event_view.py`'s `_round_tile` controls and `_single_game_editors`): its kind,
//! best of 1 or 3, a best of 1's game as three segmented choices, its notes, and changing the opponent or deleting
//! the round. A segment tapped again clears that choice.

use dioxus::prelude::*;
use timtapper_catalog::Leader;
use timtapper_events::{GameChange, GameResult, Kind, Round, RoundChange};
use timtapper_i18n::fill;
use timtapper_ui_shared::{IconView, PickRequest, Question, icons, use_appearance, use_confirmer, use_picker};

use crate::edits::Edits;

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

/// The editors of an opened round.
#[component]
pub fn RoundEditors(round: Round, edits: Edits) -> Element {
    let appearance = use_appearance();
    let picker = use_picker();
    let confirmer = use_confirmer();
    let tr = |s: &str| appearance.tr(s);
    let is_bye = round.kind == Kind::Bye;
    let round_no = round.round_no;
    let set_kind = {
        let (round, edits) = (round.clone(), edits.clone());
        move |kind: Option<String>| {
            let Some(kind) = kind.as_deref().and_then(Kind::from_key).filter(|k| *k != round.kind) else {
                return;
            };
            if round.kind == Kind::Bye {
                // a bye has no opponent: pick the one this round is now played against (it stays a bye if dismissed)
                let edits = edits.clone();
                picker.open(PickRequest {
                    title: appearance.tr("Opponent's leader"),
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
                return;
            }
            let keep = if kind == Kind::Bye { 0 } else { round.best_of };
            edits.cut_round(
                &round,
                keep,
                RoundChange {
                    kind: Some(kind),
                    ..RoundChange::default()
                },
            );
        }
    };
    let set_best_of = {
        let (round, edits) = (round.clone(), edits.clone());
        move |value: Option<String>| {
            let Some(best_of) = value.and_then(|v| v.parse::<u8>().ok()).filter(|b| *b != round.best_of) else {
                return;
            };
            edits.cut_round(
                &round,
                best_of,
                RoundChange {
                    best_of: Some(best_of),
                    ..RoundChange::default()
                },
            );
        }
    };
    let change_opponent = {
        let edits = edits.clone();
        move |_| {
            let edits = edits.clone();
            picker.open(PickRequest {
                title: appearance.tr("Opponent's leader"),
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
    };
    let delete = {
        let edits = edits.clone();
        move |_| {
            let edits = edits.clone();
            confirmer.ask(Question {
                title: fill(&appearance.tr("Delete round {n}?"), &[("n", &round_no.to_string())]),
                body: appearance.tr("This round and its notes will be removed."),
                confirm: appearance.tr("Delete"),
                cancel: appearance.tr("Cancel"),
                on_yes: Callback::new(move |()| {
                    edits.delete_round(round_no);
                }),
            });
        }
    };
    let notes_edits = edits.clone();
    let stored_notes = round.notes.clone();
    let kinds = segments(&[("swiss", tr("Swiss")), ("top_cut", tr("Top cut")), ("bye", tr("Bye"))]);
    let best_ofs = segments(&[("1", tr("Best of 1")), ("3", tr("Best of 3"))]);
    rsx! {
        div { class: "round-editors",
            Segmented { segments: kinds, picked: Some(round.kind.key().to_owned()), testid: "kind", on_pick: set_kind }
            if !is_bye {
                Segmented { segments: best_ofs, picked: Some(round.best_of.to_string()), testid: "best-of", on_pick: set_best_of }
            }
            if !is_bye && round.best_of == 1 {
                SingleGame { round: round.clone(), edits: edits.clone() }
            }
            label { class: "field notes", "data-testid": "round-notes",
                span { class: "field-label", {tr("Round notes")} }
                textarea { rows: 1, value: "{round.notes}", "aria-label": tr("Round notes"),
                    onchange: move |e| {
                        if e.value() != stored_notes {
                            notes_edits.round(round_no, &RoundChange { notes: Some(e.value()), ..RoundChange::default() });
                        }
                    },
                }
            }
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
