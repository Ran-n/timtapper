/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:20:27.337923
+ Revised: 	2026/12/15 15:01:57.290563
*/

//! The summary (the Python app's (1.5.0) `ui/stats_view.py`'s `_summary`): the win rate with its bar, record and event
//! count; the splits by turn, die and who chose; games and byes; the best and worst matchups, each on its own row; and
//! the recent form.

use dioxus::prelude::*;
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
        }
        Split { left: (tr("Going 1st"), summary.first), right: (tr("Going 2nd"), summary.second) }
        Split { left: (tr("Won the die roll"), summary.die_won), right: (tr("Lost the die roll"), summary.die_lost) }
        Split { left: (tr("You chose turn"), summary.chose), right: (tr("They chose turn"), summary.opp_chose) }
        div { class: "tiles", "data-testid": "games",
            StatTile { label: tr("Games"), RecordBadges { record: summary.games, size: 15.0 } }
            if summary.byes > 0 {
                StatTile { label: tr("Byes"), BigNumber { value: summary.byes.to_string(), size: 22.0 } }
            }
        }
        MatchupTile { label: tr("Best matchup"), matchup: summary.best.clone() }
        MatchupTile { label: tr("Worst matchup"), matchup: summary.worst.clone() }
        StatTile { label: tr("Recent form"),
            div { class: "form", "data-testid": "recent-form",
                if summary.recent.is_empty() {
                    span { "—" }
                }
                for (i, result) in summary.recent.iter().enumerate() {
                    span { key: "{i}", class: "form-chip", background: "{result_color(*result)}", {result_letter(&appearance, *result)} }
                }
            }
        }
    }
}

/// Two records side by side.
#[component]
fn Split(left: (String, timtapper_events::Record), right: (String, timtapper_events::Record)) -> Element {
    rsx! {
        div { class: "tiles",
            StatTile { label: left.0, RecordBadges { record: left.1, size: 15.0 } }
            StatTile { label: right.0, RecordBadges { record: right.1, size: 15.0 } }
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
