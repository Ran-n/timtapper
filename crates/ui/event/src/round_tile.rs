/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:57.117571
+ Revised: 	2026/12/21 15:20:57.022205
*/

//! One round as an expandable tile (the Python app's (1.5.0) `ui/event_view.py`'s `_round_tile`, `_round_label`): the
//! round number (with "TC" for a top cut), the opponent (or the bye's joker) and the badges on the top line, a best of
//! 3's games under it, the notes below, wrapped rather than cut. Rounds start collapsed and stay open once opened,
//! across edits.

use std::collections::BTreeSet;

use dioxus::prelude::*;
use timtapper_events::{Kind, Round, RoundField};
use timtapper_i18n::fill;
use timtapper_ui_shared::{
    ByePortrait, IconView, LeaderRow, RowLook, icons, leader_of, use_appearance, use_leaders, use_picker,
};

use crate::{
    badges::{GameLines, Indicators},
    edits::Edits,
    round_editors::{RoundEditors, open_opponent_picker},
    tcg::{TcgTag, round_field, round_gathered},
};

/// Round `round`'s tile; `open` holds the round numbers the person opened.
#[component]
pub fn RoundTile(round: Round, edits: Edits, open: Signal<BTreeSet<u32>>) -> Element {
    let round_no = round.round_no;
    let is_open = open.read().contains(&round_no);
    let played_bo3 = round.best_of == 3 && round.kind != Kind::Bye;
    let mut open = open;
    let toggle = move |_| {
        let mut opened = open.write();
        if !opened.remove(&round_no) {
            opened.insert(round_no);
        }
    };
    // The toggle is a button of its own; the badges beside and below it are siblings, not children, since a button
    // may hold no other control. The toggle's overlay covers the head, so a tap on a badge's bare area still opens the
    // round, while each badge button (`.cycler`) sits above the overlay and takes its own tap.
    // the `open` class has no style of its own: the rendered tests wait for it (`[data-testid=round-N].open`)
    rsx! {
        div { class: if is_open { "round-tile open" } else { "round-tile" }, "data-testid": "round-{round_no}",
            div { class: "round-head",
                div { class: "round-title", "data-testid": "round-title",
                    button { class: "round-toggle", "aria-expanded": "{is_open}", "data-testid": "round-head", onclick: toggle,
                        RoundLabel { round_no, kind: round.kind }
                        Opponent { round: round.clone() }
                    }
                    Indicators { round: round.clone(), edits: edits.clone() }
                    TcgTag { provenance: round_field(&round, RoundField::Games) }
                    if round.kind != Kind::Bye && round.opponent.is_none() {
                        LeaderToFill { round_no, edits: edits.clone() }
                    }
                }
                if round.kind != Kind::Bye && (round.opponent_name.is_some() || round.table_no.is_some()) {
                    GatheredLine { round: round.clone() }
                }
                if played_bo3 {
                    GameLines { round: round.clone(), edits: edits.clone() }
                }
                if !round.notes.is_empty() {
                    p { class: "row-notes", "data-testid": "row-notes", "{round.notes}" }
                }
            }
            if is_open {
                RoundEditors { round, edits, open }
            }
        }
    }
}

/// The round's opponent's leader, or the bye's automatic win.
#[component]
fn Opponent(round: Round) -> Element {
    let appearance = use_appearance();
    let leaders = use_leaders();
    let tr = |s: &str| appearance.tr(s);
    if round.kind == Kind::Bye {
        return rsx! {
            span { class: "leader-row",
                span { class: "color-bar", style: "width: 8px; height: 30px; background: var(--tertiary);" }
                ByePortrait { size: 30.0 }
                span { class: "leader-texts",
                    span { class: "bye-name", {tr("Bye")} }
                    span { class: "caption", {tr("Automatic win")} }
                }
            }
        };
    }
    let opponent = round.opponent.as_ref().map(|r| leader_of(r, &leaders));
    // a round without its leader shows only the blank portrait: the "Leader to fill" button beside it says the rest,
    // and a label here too said it twice
    rsx! {
        LeaderRow {
            leader: opponent,
            placeholder: String::new(),
            look: RowLook { size: 11.0, portrait: Some(30.0), short: true, hide_code: true },
        }
    }
}

/// The prompt on a round whose opponent's leader isn't picked (a round TCG+ gave, which never carries a leader): a
/// button of its own beside the badges, opening the leader picker.
#[component]
fn LeaderToFill(round_no: u32, edits: Edits) -> Element {
    let appearance = use_appearance();
    let picker = use_picker();
    let title = appearance.tr("Opponent's leader");
    rsx! {
        button { class: "cycler leader-to-fill", "data-testid": "leader-to-fill",
            onclick: move |_| open_opponent_picker(&edits, picker, title.clone(), round_no),
            IconView { icon: icons::SWAP_HORIZ, size: 16.0 }
            {appearance.tr("Leader to fill")}
        }
    }
}

/// The table and the opponent's name of a round TCG+ gave: "Table 12 · Alex Tester", tagged where it came from TCG+.
#[component]
fn GatheredLine(round: Round) -> Element {
    let appearance = use_appearance();
    let table = round
        .table_no
        .clone()
        .map(|t| fill(&appearance.tr("Table {table}"), &[("table", &t)]));
    let text = [table, round.opponent_name.clone()]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ");
    rsx! {
        p { class: "row-gathered", "data-testid": "row-gathered",
            TcgTag { provenance: round_gathered(&round) }
            span { "{text}" }
        }
    }
}

/// "R3", in the top-cut gold with "TC" under it for a top-cut round.
#[component]
fn RoundLabel(round_no: u32, kind: Kind) -> Element {
    let appearance = use_appearance();
    let top_cut = kind == Kind::TopCut;
    rsx! {
        span { class: if top_cut { "round-label top-cut" } else { "round-label" },
            span { class: "heavy", {fill(&appearance.tr("R{round_no}"), &[("round_no", &round_no.to_string())])} }
            if top_cut {
                span { class: "stage", "data-testid": "top-cut-tag", {appearance.tr("TC")} }
            }
        }
    }
}
