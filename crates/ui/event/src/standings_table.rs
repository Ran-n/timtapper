/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 17:05:00.000000
+ Revised: 	2026/12/25 00:04:28.869108
*/

//! The picked round's standings table of a linked event: the header, the window of rows (the own row highlighted),
//! and "show all" to draw every row. The window is `standings_window`'s; this module only draws it.

use dioxus::prelude::*;
use timtapper_events::{EventStore, StandingRow};
use timtapper_i18n::fill;
use timtapper_prefs::STANDINGS_ALL;
use timtapper_ui_shared::{remember_setting, use_appearance, use_services};

use crate::standings_read::Round;
use crate::standings_section::{is_true, unreadable};
use crate::standings_window::{Slot, Span, drawn, window};

/// The picked round's table: the header row, the window of rows, and the "show all" toggle.
#[component]
pub fn Table(event_id: i64, round: Round) -> Element {
    let services = use_services();
    let appearance = use_appearance();
    let rows = match services.read(|store| store.standings(event_id, round)) {
        Ok(rows) => rows,
        Err(error) => return unreadable(&error, &appearance),
    };
    let own = rows.iter().position(|r| r.is_self);
    let mut all = use_signal(|| is_true(services.settings.get(STANDINGS_ALL).as_deref()));
    let slots = window(rows.len(), own, if all() { Span::All } else { Span::Window });
    let folded = rows.len() > drawn(rows.len(), own);
    let toggle = {
        let settings = services.settings.clone();
        move |_| {
            let now = !all();
            remember_setting(settings.as_ref(), STANDINGS_ALL, if now { "true" } else { "false" });
            all.set(now);
        }
    };
    let label = if all() {
        appearance.tr("Show fewer")
    } else {
        fill(
            &appearance.tr("Show all {n} players"),
            &[("n", &rows.len().to_string())],
        )
    };
    rsx! {
        div { class: "standings-table", "data-testid": "standings-table", "data-round": "{round}", role: "table",
            div { class: "standings-head", role: "row",
                span { role: "columnheader", "#" }
                span { role: "columnheader", {appearance.tr("Player")} }
                span { role: "columnheader", {appearance.tr("Record")} }
                span { role: "columnheader", {appearance.tr("Points")} }
                span { role: "columnheader", "OMW" }
                span { role: "columnheader", "OOMW" }
            }
            for slot in slots {
                {slot_view(slot, &rows, &appearance)}
            }
        }
        if folded || all() {
            button { class: "text-button", "data-testid": "standings-all", onclick: toggle, {label} }
        }
    }
}

/// One slot of the window: a row, or the gap line for the rows folded away.
fn slot_view(slot: Slot, rows: &[StandingRow], appearance: &timtapper_ui_shared::Appearance) -> Element {
    match slot {
        Slot::Row(index) => rsx! { StandingLine { row: rows[index].clone() } },
        Slot::Gap(hidden) => {
            let text = appearance.with_tr(|t| match hidden {
                1 => t("1 player not shown"),
                n => fill(&t("{n} players not shown"), &[("n", &n.to_string())]),
            });
            rsx! {
                div { class: "standings-gap", "data-testid": "standings-gap", role: "row",
                    span { role: "cell", "aria-colspan": "6", "{text}" }
                }
            }
        }
    }
}

/// One row of the table: rank, name, record, points and the two tiebreakers; the person's own row is marked.
#[component]
fn StandingLine(row: StandingRow) -> Element {
    let appearance = use_appearance();
    // an empty name is a hidden row (TCG+ shows no name for it): the table says so, in the reader's language
    let name = if row.player_name.is_empty() {
        appearance.tr("Hidden player")
    } else {
        row.player_name.clone()
    };
    let class = if row.is_self {
        "standings-row own"
    } else {
        "standings-row"
    };
    let testid = if row.is_self { "standings-own" } else { "standings-row" };
    rsx! {
        div { class, "data-testid": testid, role: "row",
            span { class: "standings-rank", role: "cell", "{row.rank}" }
            span { class: "standings-name", role: "cell", "{name}" }
            span { class: "standings-record", role: "cell", {record_text(&row)} }
            span { class: "standings-points", role: "cell", "{row.points}" }
            span { class: "standings-pct", role: "cell", {percent(row.omw)} }
            span { class: "standings-pct", role: "cell", {percent(row.oomw)} }
        }
    }
}

/// "3-1", or "3-1-1" with draws.
#[must_use]
pub fn record_text(row: &StandingRow) -> String {
    if row.draws == 0 {
        format!("{}-{}", row.wins, row.losses)
    } else {
        format!("{}-{}-{}", row.wins, row.losses, row.draws)
    }
}

/// A win rate as "58.3%", or a dash when TCG+ gave none.
#[must_use]
pub fn percent(value: Option<f64>) -> String {
    value.map_or_else(|| "–".to_owned(), |v| format!("{v:.1}%"))
}
