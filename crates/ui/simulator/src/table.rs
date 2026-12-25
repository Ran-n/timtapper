/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/13 19:48:10.866220
+ Revised: 	2026/12/25 18:00:02.420225
*/

//! The quick check: every final record of an event's rounds, best first, with the top it makes for sure, the top
//! percentage that is, and the ranks it can finish at (the exact bounds, by wins only).

use dioxus::prelude::*;
use timtapper_i18n::{Translate, fill};
use timtapper_standings::{FinalRank, Outlook, Sure};
use timtapper_ui_shared::{Section, use_appearance};

/// The records an event of `rounds` rounds among `players` can end on.
#[component]
pub fn RecordTable(players: u32, rounds: usize, outlook: Outlook) -> Element {
    let appearance = use_appearance();
    rsx! {
        Section { title: appearance.tr("Where each record finishes") }
        div { class: "sim-table", role: "list", "data-testid": "sim-table",
            for finish in outlook.finals.iter().rev().copied() {
                RecordRow { key: "{finish.wins}", players, rounds, finish }
            }
        }
        p { class: "text sim-note",
            {appearance.tr("By wins alone: tiebreakers decide the place inside each range. The percentage is the worst place of the range.")}
        }
    }
}

/// One record: "5-1 · Top 8 · top 11 % · #2–#7".
#[component]
fn RecordRow(players: u32, rounds: usize, finish: FinalRank) -> Element {
    let appearance = use_appearance();
    let record = format!("{}-{}", finish.wins, rounds - finish.wins);
    let percent = finish.top_percent(players).to_string();
    rsx! {
        div { class: "sim-row", role: "listitem", "data-testid": "sim-row-{record}",
            span { class: "sim-row-record", "{record}" }
            span { class: "sim-row-top", {appearance.with_tr(|t| sure_top(t, finish.sure(players)))} }
            span { class: "sim-row-numbers",
                span { class: "sim-row-percent", {fill(&appearance.tr("top {n} %"), &[("n", &percent)])} }
                span { class: "caption", {ranks(finish)} }
            }
        }
    }
}

/// The top a record makes for sure, or the one it surely misses; empty when it says nothing.
fn sure_top(tr: Translate<'_>, sure: Sure) -> String {
    match sure {
        Sure::Inside(1) => tr("1st place"),
        Sure::Inside(n) => fill(&tr("Top {n}"), &[("n", &n.to_string())]),
        Sure::Outside(n) => fill(&tr("Outside the top {n}"), &[("n", &n.to_string())]),
        Sure::Nothing => String::new(),
    }
}

/// "#2–#7", or "#1" when there is only one.
fn ranks(finish: FinalRank) -> String {
    if finish.best == finish.worst {
        return format!("#{}", finish.best);
    }
    format!("#{}–#{}", finish.best, finish.worst)
}
