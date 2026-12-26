/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/25 16:14:58.638975
+ Revised: 	2026/12/26 02:25:14.996697
*/

//! The "Tops you can reach" section of an event in progress: a fold, open until you close it, with the Swiss rounds the
//! answer counts on (the rules' number for the players; an event can have others, so it is stepped here and kept per
//! event) and every top with how sure it is (`reach`). With no player count it asks for one on the event's day.

use dioxus::prelude::*;
use timtapper_events::Event;
use timtapper_prefs::TOPS_OPEN;
use timtapper_standings::MAX_ROUNDS;
use timtapper_stats::History;
use timtapper_ui_shared::{
    Reach, SteppedRounds, Stepper, Tops, remember_setting, step_rounds, stepped_rounds, use_appearance, use_services,
};

use crate::reach::{in_swiss, played, reach_of, swiss_rounds};
use crate::standings_read::latest_table;

/// The section; nothing for an event past its Swiss rounds.
#[component]
pub fn TopsSection(event: Event) -> Element {
    let services = use_services();
    let appearance = use_appearance();
    let settings = services.settings.clone();
    let mut open = use_signal(|| settings.get(TOPS_OPEN).as_deref() != Some("false"));
    if !in_swiss(&event) {
        return rsx! {};
    }
    if event.players.is_none() {
        let today = event.date == timtapper_clock::today_local();
        return rsx! {
            if today {
                p { class: "text", "data-testid": "tops-prompt",
                    {appearance.tr("Type how many players there are to see which tops you can reach.")}
                }
            }
        };
    }
    let toggle = move |_| {
        let now = !open();
        remember_setting(settings.as_ref(), TOPS_OPEN, if now { "true" } else { "false" });
        open.set(now);
    };
    rsx! {
        div { class: "fold-section", "data-testid": "tops-section",
            button { class: "fold-toggle", "aria-expanded": "{open()}", "data-testid": "tops-toggle", onclick: toggle,
                span { class: "heavy", {appearance.tr("Tops you can reach")} }
                span { class: "chevron", "aria-hidden": "true", if open() { "▾" } else { "▸" } }
            }
            if open() {
                Answer { event }
            }
        }
    }
}

/// The rounds counted on, and the tops.
#[component]
fn Answer(event: Event) -> Element {
    let services = use_services();
    let appearance = use_appearance();
    let history = use_context::<Memo<Option<History>>>();
    let id = event.id;
    let settings = services.settings.clone();
    let players = event.players.unwrap_or_default();
    // the setting is read again after each step
    let mut steps = use_signal(|| 0_u32);
    let _ = steps();
    let (latest, standings_unread) = match services.read(|store| latest_table(store, id, event.rounds.len())) {
        Ok(latest) => (latest, false),
        Err(error) => {
            tracing::warn!(%error, "standings unreadable: the tops are read from the record alone");
            (None, true)
        }
    };
    let keep = use_callback(move |rounds: usize| {
        let stepped = SteppedRounds {
            event: id,
            players,
            rounds,
        };
        step_rounds(settings.as_ref(), stepped);
        steps += 1;
    });
    // a table ahead of the results typed counts as rounds played
    let held = latest
        .as_ref()
        .and_then(|(round, _)| usize::try_from(*round).ok())
        .unwrap_or_default();
    let least = played(&event).max(held).max(1);
    let set = stepped_rounds(services.settings.as_ref(), id, players).filter(|n| (1..=MAX_ROUNDS).contains(n));
    let rounds = swiss_rounds(&event, set).map(|n| n.max(held));
    let table = latest.as_ref().map(|(round, rows)| (*round, rows.as_slice()));
    let reach = rounds
        .and_then(|n| reach_of(&event, n, table, history.read().as_ref()))
        .map(|reach| Reach {
            standings_unread,
            ..reach
        });
    // with no number from the rules the steps start at the rounds played
    let shown = rounds.unwrap_or(least);
    let step = |to: usize, can: bool| can.then(|| Callback::new(move |()| keep.call(to)));
    rsx! {
        Stepper {
            label: appearance.tr("Swiss rounds"),
            value: shown,
            fewer_label: appearance.tr("Fewer rounds"),
            more_label: appearance.tr("More rounds"),
            fewer: step(shown.saturating_sub(1), shown > least),
            more: step(shown + 1, shown < MAX_ROUNDS),
            testid: "swiss-rounds",
        }
        match reach {
            Some(reach) => rsx! { Tops { reach } },
            None => rsx! {
                p { class: "text", "data-testid": "tops-none",
                    {appearance.tr("The tops can't be worked out for this many players and rounds.")}
                }
            },
        }
    }
}
