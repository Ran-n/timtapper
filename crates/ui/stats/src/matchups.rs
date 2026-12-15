/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:20:27.134228
+ Revised: 	2026/12/15 15:01:57.018715
*/

//! The matchup table (the Python app's (1.5.0) `ui/stats_view.py`'s `_matchups`): one card per opponent with the
//! record, the win rate and the record going first and second.

use dioxus::prelude::*;
use timtapper_i18n::fill;
use timtapper_stats::Matchup;
use timtapper_ui_shared::{Card, LeaderRow, RecordBadges, leader_of, use_appearance, use_leaders};

/// Every matchup, or a line saying there are none.
#[component]
pub fn MatchupList(matchups: Vec<Matchup>) -> Element {
    let appearance = use_appearance();
    let leaders = use_leaders();
    let tr = |s: &str| appearance.tr(s);
    if matchups.is_empty() {
        return rsx! { p { class: "text", {tr("No games logged yet")} } };
    }
    rsx! {
        for (i, m) in matchups.into_iter().enumerate() {
            {
                let opponent = m.opponent.as_ref().map(|r| leader_of(r, &leaders));
                let split = |r: timtapper_events::Record| if r.games() > 0 { r.label() } else { "—".to_owned() };
                let sides = fill(&tr("1st {first} · 2nd {second}"), &[("first", &split(m.first)), ("second", &split(m.second))]);
                rsx! {
                    Card { key: "{i}", class: "matchup", testid: "matchup",
                        LeaderRow { leader: opponent, placeholder: tr("Unknown leader"), look: timtapper_ui_shared::RowLook { size: 14.0, ..Default::default() } }
                        div { class: "matchup-numbers",
                            RecordBadges { record: m.record }
                            span { class: "caption", "{sides}" }
                        }
                    }
                }
            }
        }
    }
}
