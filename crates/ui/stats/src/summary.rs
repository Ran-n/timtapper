/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:20:27.337923
+ Revised: 	2026/12/25 18:00:02.889786
*/

//! The summary (the Python app's (1.5.0) `ui/stats_view.py`'s `_summary`): the win rate with its bar, record and event
//! count and the recent form; one card comparing the splits by turn, die and who chose, with games and byes; and the
//! best and worst matchups, each on its own row.

use dioxus::prelude::*;
use timtapper_events::{GameResult, Record};
use timtapper_stats::{Matchup, Summary, percent};
use timtapper_ui_shared::{
    BigNumber, Caption, Card, LeaderRow, RecordBadges, RowLook, StatTile, leader_of, rate_color, result_color,
    result_letter, use_appearance, use_leaders,
};

/// Every tile of `summary`.
#[component]
pub fn SummaryTiles(summary: Summary) -> Element {
    let appearance = use_appearance();
    let tr = |s: &str| appearance.tr(s);
    let record = summary.record;
    let rate = rate_color(record);
    let fill_width = record.win_rate().unwrap_or(0.0) * 100.0;
    rsx! {
        Card { class: "hero", testid: "hero",
            div { class: "hero-numbers",
                div { class: "grow", Caption { text: tr("Win rate") } BigNumber { value: percent(record.win_rate()), color: rate, size: 44.0 } }
                div { class: "end", Caption { text: tr("Record") } BigNumber { value: record.label(), size: 22.0 } }
                div { class: "end", Caption { text: tr("Events") } BigNumber { value: summary.events.to_string(), size: 22.0 } }
            }
            div { class: "rate-bar", span { width: "{fill_width:.1}%", background: "{rate}" } }
            RecentForm { results: summary.recent.clone() }
        }
        Card { class: "splits", testid: "splits",
            Split { left: (tr("Going 1st"), summary.first), right: (tr("Going 2nd"), summary.second) }
            Split { left: (tr("Won the die roll"), summary.die_won), right: (tr("Lost the die roll"), summary.die_lost) }
            Split { left: (tr("You chose turn"), summary.chose), right: (tr("They chose turn"), summary.opp_chose) }
            div { class: "split", "data-testid": "games",
                Side { label: tr("Games"), record: summary.games }
                if summary.byes > 0 {
                    div { class: "side",
                        Caption { text: tr("Byes") }
                        BigNumber { value: summary.byes.to_string(), size: 20.0 }
                    }
                }
            }
        }
        MatchupTile { label: tr("Best matchup"), matchup: summary.best.clone() }
        MatchupTile { label: tr("Worst matchup"), matchup: summary.worst.clone() }
    }
}

/// The last results, oldest first.
#[component]
fn RecentForm(results: Vec<GameResult>) -> Element {
    let appearance = use_appearance();
    rsx! {
        div { class: "recent",
            Caption { text: appearance.tr("Recent form") }
            div { class: "form", "data-testid": "recent-form",
                if results.is_empty() {
                    span { "—" }
                }
                for (i, result) in results.into_iter().enumerate() {
                    span { key: "{i}", class: "form-chip", background: "{result_color(result)}", {result_letter(&appearance, result)} }
                }
            }
        }
    }
}

/// Two records to compare, side by side.
#[component]
fn Split(left: (String, Record), right: (String, Record)) -> Element {
    rsx! {
        div { class: "split",
            Side { label: left.0, record: left.1 }
            Side { label: right.0, record: right.1 }
        }
    }
}

/// One side of a comparison: the record and, as a bar too, its win rate.
#[component]
fn Side(label: String, record: Record) -> Element {
    let width = record.win_rate().unwrap_or(0.0) * 100.0;
    rsx! {
        div { class: "side",
            Caption { text: label }
            RecordBadges { record, size: 15.0 }
            div { class: "rate-bar thin", span { width: "{width:.1}%", background: "{rate_color(record)}" } }
        }
    }
}

/// A best or worst matchup on its own row; "Not enough games" until one has enough.
#[component]
fn MatchupTile(label: String, matchup: Option<Matchup>) -> Element {
    let appearance = use_appearance();
    let leaders = use_leaders();
    let Some(matchup) = matchup else {
        return rsx! { StatTile { label, span { class: "muted", {appearance.tr("Not enough games")} } } };
    };
    let opponent = matchup.opponent.as_ref().map(|r| leader_of(r, &leaders));
    rsx! {
        StatTile { label,
            div { class: "matchup-line", "data-testid": "matchup-line",
                LeaderRow { leader: opponent, placeholder: appearance.tr("Unknown leader"), look: RowLook { size: 14.0, hide_code: true, ..RowLook::default() } }
                RecordBadges { record: matchup.record }
            }
        }
    }
}
