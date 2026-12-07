/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:57.117571
+ Revised: 	2026/12/05 22:13:57.117571
*/

//! One round as an expandable tile (`ui/event_view.py`'s `_round_tile`, `_round_label`): the round number (with "TC"
//! for a top cut), the opponent (or the bye's joker) and the badges on the top line, a best of 3's games under it,
//! the notes below, wrapped rather than cut. Rounds start collapsed and stay open once opened, across edits.

use std::collections::BTreeSet;

use dioxus::prelude::*;
use timtapper_events::{Kind, Round};
use timtapper_ui_shared::{ByePortrait, LeaderRow, RowLook, leader_of, use_appearance, use_leaders};

use crate::{
    badges::{GameLines, Indicators},
    edits::Edits,
    round_editors::RoundEditors,
};

/// Round `round`'s tile; `open` holds the round numbers the person opened.
#[component]
pub fn RoundTile(round: Round, edits: Edits, open: Signal<BTreeSet<u32>>) -> Element {
    let appearance = use_appearance();
    let leaders = use_leaders();
    let tr = |s: &str| appearance.tr(s);
    let round_no = round.round_no;
    let is_open = open.read().contains(&round_no);
    let is_bye = round.kind == Kind::Bye;
    let played_bo3 = round.best_of == 3 && !is_bye;
    let opponent = round.opponent.as_ref().map(|r| leader_of(r, &leaders));
    let mut open = open;
    let toggle = move |_| {
        let mut opened = open.write();
        if !opened.remove(&round_no) {
            opened.insert(round_no);
        }
    };
    rsx! {
        div { class: if is_open { "round-tile open" } else { "round-tile" }, "data-testid": "round-{round_no}",
            div { class: "round-head", role: "button", "aria-expanded": "{is_open}", "data-testid": "round-head", onclick: toggle,
                div { class: "round-title", "data-testid": "round-title",
                    RoundLabel { round_no, top_cut: round.kind == Kind::TopCut }
                    if is_bye {
                        span { class: "leader-row",
                            span { class: "color-bar", style: "width: 8px; height: 30px; background: var(--tertiary);" }
                            ByePortrait { size: 30.0 }
                            span { class: "leader-texts",
                                span { class: "bye-name", {tr("Bye")} }
                                span { class: "caption", {tr("Automatic win")} }
                            }
                        }
                    } else {
                        LeaderRow {
                            leader: opponent,
                            placeholder: tr("Unknown leader"),
                            look: RowLook { size: 11.0, portrait: Some(30.0), short: true, hide_code: true },
                        }
                    }
                    Indicators { round: round.clone(), edits: edits.clone() }
                }
                if played_bo3 {
                    GameLines { round: round.clone(), edits: edits.clone() }
                }
                if !round.notes.is_empty() {
                    p { class: "row-notes", "data-testid": "row-notes", "{round.notes}" }
                }
            }
            if is_open {
                RoundEditors { round, edits }
            }
        }
    }
}

/// "R3", in the top-cut gold with "TC" under it for a top-cut round.
#[component]
fn RoundLabel(round_no: u32, top_cut: bool) -> Element {
    let appearance = use_appearance();
    rsx! {
        span { class: if top_cut { "round-label top-cut" } else { "round-label" },
            span { class: "heavy", "R{round_no}" }
            if top_cut {
                span { class: "stage", "data-testid": "top-cut-tag", {appearance.tr("TC")} }
            }
        }
    }
}
