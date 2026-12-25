/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:20:20.205429
+ Revised: 	2026/12/25 18:00:02.829938
*/

//! The Opponents view: one row per person you played, with your record against them. A tap opens a row in place to
//! every round against them, and a tap on a round opens its event. Which rows are open lasts for the visit only.
//! Other people's names stay on the device: they are never logged and never on a share card.

use dioxus::prelude::*;
use timtapper_events::{Event, GameResult};
use timtapper_i18n::fill;
use timtapper_stats::{Filters, ListKey, OpponentKey, OpponentRound, OpponentStats, any_named, arranged, opponents};
use timtapper_ui_shared::{
    Card, LeaderRow, RecordBadges, RowLook, leader_of, use_appearance, use_leaders, use_services,
};

use crate::tools::{ListKind, ListTools, NothingListed, kept_listing};

/// How many people show before "Show all".
const FIRST_ROWS: usize = 10;

/// The Opponents view for the events and filters the Stats tab shows.
#[component]
pub fn OpponentsSection(events: Vec<Event>, filters: Filters, on_open: Callback<i64>) -> Element {
    let appearance = use_appearance();
    let services = use_services();
    let listing = use_signal(|| kept_listing(services.settings.as_ref(), ListKind::Opponents));
    let people = opponents(&events, &filters);
    let empty = if any_named(&events) {
        appearance.tr("No opponents match these filters.")
    } else {
        appearance.tr("No opponents' names yet: import events from TCG+ or add names to your rounds.")
    };
    let nobody = people.is_empty();
    let shown = arranged(people, &listing.read(), |person| ListKey {
        text: person.name.clone(),
        record: person.record,
        last_played: person.last_played.clone(),
    });
    rsx! {
        if nobody {
            p { class: "text", "{empty}" }
        } else {
            ListTools { kind: ListKind::Opponents, listing }
            if shown.is_empty() {
                NothingListed { kind: ListKind::Opponents, listing }
            }
            OpponentList { people: shown, on_open }
        }
    }
}

/// The rows, the first ones and then "Show all", with the open rows remembered for this visit.
#[component]
fn OpponentList(people: Vec<OpponentStats>, on_open: Callback<i64>) -> Element {
    let appearance = use_appearance();
    let mut all = use_signal(|| false);
    let mut open = use_signal(Vec::<OpponentKey>::new);
    let on_toggle = use_callback(move |key: OpponentKey| {
        let mut list = open.write();
        match list.iter().position(|k| *k == key) {
            Some(at) => {
                list.remove(at);
            }
            None => list.push(key),
        }
    });
    let total = people.len();
    let showing_all = *all.read() || total <= FIRST_ROWS;
    let shown = if showing_all { total } else { FIRST_ROWS };
    let show_all = fill(&appearance.tr("Show all ({count})"), &[("count", &total.to_string())]);
    rsx! {
        for (i, person) in people.into_iter().take(shown).enumerate() {
            {
                let is_open = open.read().contains(&person.key);
                rsx! {
                    OpponentCard { key: "{i}", opponent: person, is_open, on_toggle, on_open }
                }
            }
        }
        if !showing_all {
            div { class: "centered",
                button { class: "text-button", "data-testid": "opponents-show-all", onclick: move |_| all.set(true),
                    "{show_all}"
                }
            }
        }
    }
}

/// One person: the row (a tap opens or closes it) and, open, their rounds.
#[component]
fn OpponentCard(
    opponent: OpponentStats,
    is_open: bool,
    on_toggle: Callback<OpponentKey>,
    on_open: Callback<i64>,
) -> Element {
    let appearance = use_appearance();
    let played = format!("{} {}", appearance.tr("Last played"), opponent.last_played);
    let key = opponent.key.clone();
    rsx! {
        Card { class: "opponent", testid: "opponent",
            button { class: "opponent-head", "data-testid": "opponent-toggle", "aria-expanded": "{is_open}",
                onclick: move |_| on_toggle.call(key.clone()),
                span { class: "opponent-name", "{opponent.name}" }
                span { class: "matchup-numbers",
                    RecordBadges { record: opponent.record }
                    span { class: "caption", "{played}" }
                }
            }
            if is_open {
                div { class: "opponent-rounds",
                    for round in opponent.rounds {
                        RoundLine { round, on_open }
                    }
                }
            }
        }
    }
}

/// One round against a person: a tap opens its event.
#[component]
fn RoundLine(round: OpponentRound, on_open: Callback<i64>) -> Element {
    let appearance = use_appearance();
    let leaders = use_leaders();
    let leader = round.leader.as_ref().map(|r| leader_of(r, &leaders));
    let result = match round.result {
        GameResult::Win => appearance.tr("Win"),
        GameResult::Loss => appearance.tr("Loss"),
    };
    let when = format!("{} · {}", round.event_name, round.date);
    let id = round.event_id;
    rsx! {
        Card { class: "opponent-round", testid: "opponent-round", onclick: move |_| on_open.call(id),
            LeaderRow {
                leader,
                placeholder: appearance.tr("Leader to fill"),
                look: RowLook { size: 13.0, ..Default::default() },
            }
            span { class: "opponent-meta",
                span { class: "caption", "{when}" }
                span { class: "caption", "{result}" }
            }
        }
    }
}
