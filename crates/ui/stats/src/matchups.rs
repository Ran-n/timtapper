/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:20:27.134228
+ Revised: 	2026/12/25 18:00:02.749151
*/

//! The matchup table (the Python app's (1.5.0) `ui/stats_view.py`'s `_matchups`): one card per opponent with the
//! record, the win rate and the record going first and second.

use dioxus::prelude::*;
use timtapper_i18n::fill;
use timtapper_stats::{ListKey, Matchup, arranged};
use timtapper_ui_shared::{
    Card, LeaderRow, RecordBadges, RowLook, leader_of, use_appearance, use_leaders, use_services,
};

use crate::tools::{ListKind, ListTools, NothingListed, kept_listing};

/// Every matchup behind the list's tools, or a line saying there are none.
#[component]
pub fn MatchupList(matchups: Vec<Matchup>) -> Element {
    let appearance = use_appearance();
    let leaders = use_leaders();
    let services = use_services();
    let listing = use_signal(|| kept_listing(services.settings.as_ref(), ListKind::Matchups));
    if matchups.is_empty() {
        return rsx! { p { class: "text", {appearance.tr("No games logged yet")} } };
    }
    // a search finds a leader by name or by card code
    let shown = arranged(matchups, &listing.read(), |m| ListKey {
        text: m
            .opponent
            .as_ref()
            .map(|r| leader_of(r, &leaders).label())
            .unwrap_or_default(),
        record: m.record,
        last_played: String::new(),
    });
    rsx! {
        ListTools { kind: ListKind::Matchups, listing }
        if shown.is_empty() {
            NothingListed { kind: ListKind::Matchups, listing }
        }
        for (i, matchup) in shown.into_iter().enumerate() {
            MatchupCard { key: "{i}", matchup }
        }
    }
}

/// One leader: the record against it, and the record going first and second.
#[component]
fn MatchupCard(matchup: Matchup) -> Element {
    let appearance = use_appearance();
    let leaders = use_leaders();
    let opponent = matchup.opponent.as_ref().map(|r| leader_of(r, &leaders));
    let split = |r: timtapper_events::Record| if r.games() > 0 { r.label() } else { "—".to_owned() };
    let sides = fill(
        &appearance.tr("1st {first} · 2nd {second}"),
        &[("first", &split(matchup.first)), ("second", &split(matchup.second))],
    );
    rsx! {
        Card { class: "matchup", testid: "matchup",
            LeaderRow { leader: opponent, placeholder: appearance.tr("Unknown leader"), look: RowLook { size: 14.0, ..Default::default() } }
            div { class: "matchup-numbers",
                RecordBadges { record: matchup.record }
                span { class: "caption", "{sides}" }
            }
        }
    }
}
