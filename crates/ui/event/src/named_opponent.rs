/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 23:32:22.221749
+ Revised: 	2026/12/25 17:59:59.911928
*/

//! The head of a round TCG+ gave a name or a table for: the opponent's name is the round's title, beside the portrait;
//! under it, the leader (or the "Leader to fill" button) and the table, in caption style, and your record against that
//! person once you have met more than this once. The button and the table
//! sit beside the round's toggle, never inside it (a button may hold no other control).

use dioxus::prelude::*;
use timtapper_events::{Kind, Record, Round};
use timtapper_i18n::fill;
use timtapper_stats::{History, percent};
use timtapper_ui_shared::{Appearance, ColorBar, LeaderPortrait, leader_of, use_appearance, use_leaders};

use crate::{edits::Edits, round_tile::LeaderToFill, tcg::TcgTag, tcg::name_provenance};

/// The portrait's size in the head.
const PORTRAIT: f64 = 30.0;

/// The round's name, trimmed, when it has one.
#[must_use]
pub fn round_name(round: &Round) -> Option<&str> {
    round.opponent_name.as_deref().map(str::trim).filter(|n| !n.is_empty())
}

/// Whether the head shows the named layout: a played round with a name or a table. A bye never does.
#[must_use]
pub fn is_named(round: &Round) -> bool {
    round.kind != Kind::Bye && (round_name(round).is_some() || round.table_no.is_some())
}

/// The toggle's accessible name for a named round: "Round 1, Player B, table 4" in the app's words. `None` for a round
/// with no name and no table, whose toggle reads its own content.
#[must_use]
pub fn toggle_label(round: &Round, appearance: Appearance) -> Option<String> {
    let number = round.round_no.to_string();
    let table = round.table_no.as_deref();
    match (round_name(round), table) {
        (Some(name), Some(table)) => Some(fill(
            &appearance.tr("Round {round}, {name}, table {table}"),
            &[("round", &number), ("name", name), ("table", table)],
        )),
        (Some(name), None) => Some(fill(
            &appearance.tr("Round {round}, {name}"),
            &[("round", &number), ("name", name)],
        )),
        (None, Some(table)) => Some(fill(
            &appearance.tr("Round {round}, table {table}"),
            &[("round", &number), ("table", table)],
        )),
        (None, None) => None,
    }
}

/// Your record against the round's opponent, when there is more to it than this round.
fn met_before(history: &History, round: &Round) -> Option<Record> {
    let here = usize::from(round.result().is_some());
    history.against(round).filter(|record| record.games() > here)
}

/// The opponent's name (or the leader, or "Opponent" when neither is known) beside the portrait, with the leader or
/// its button and the table under it.
#[component]
pub fn NamedOpponent(round: Round, edits: Edits) -> Element {
    let appearance = use_appearance();
    let leaders = use_leaders();
    let leader = round.opponent.as_ref().map(|r| leader_of(r, &leaders));
    let name = round_name(&round).map(str::to_owned);
    let title = match (&name, &leader) {
        (Some(name), _) => name.clone(),
        (None, Some(leader)) => leader.name.clone(),
        (None, None) => appearance.tr("Opponent"),
    };
    // the leader's short name is in the detail only when the title is the name, not the leader
    let short = leader
        .as_ref()
        .filter(|_| name.is_some())
        .map(|l| l.short_name().to_owned());
    let table = round
        .table_no
        .as_deref()
        .map(|t| format!("· {}", fill(&appearance.tr("Table {table}"), &[("table", t)])));
    let colors = leader.as_ref().map(|l| l.colors.clone()).unwrap_or_default();
    let fill_leader = leader.is_none();
    let provenance = name_provenance(&round);
    let met =
        try_use_context::<Memo<Option<History>>>().and_then(|history| met_before(history.read().as_ref()?, &round));
    let met = met.map(|record| {
        fill(
            &appearance.tr("Against them: {record}, {rate}"),
            &[("record", &record.label()), ("rate", &percent(record.win_rate()))],
        )
    });
    rsx! {
        span { class: "leader-row named-opponent", "data-testid": "named-opponent",
            ColorBar { colors, height: PORTRAIT }
            LeaderPortrait { leader: leader.clone(), size: PORTRAIT }
            span { class: "leader-texts",
                span { class: "round-opponent-name", "data-testid": "opponent-name", "{title}" }
                span { class: "opponent-detail", "data-testid": "opponent-detail",
                    if let Some(short) = short {
                        span { "{short}" }
                    }
                    if fill_leader {
                        LeaderToFill { round_no: round.round_no, edits: edits.clone() }
                    }
                    if let Some(table) = table {
                        span { class: "opponent-table", "data-testid": "opponent-table", "{table}" }
                    }
                    // under the name, not beside it: there it took half of the name's room on a phone
                    TcgTag { provenance }
                }
                if let Some(met) = met {
                    span { class: "opponent-detail", "data-testid": "opponent-record", "{met}" }
                }
            }
        }
    }
}
