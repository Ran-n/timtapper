/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/25 16:14:58.638975
+ Revised: 	2026/12/25 17:59:59.758154
*/

//! The "Tops you can reach" section of an event in progress: a fold, open until you close it, with the Swiss rounds the
//! answer counts on (the rules' number for the players; an event can have others, so it is stepped here and kept per
//! event) and every top with how sure it is (`reach`). With no player count it asks for one on the event's day.

use dioxus::prelude::*;
use timtapper_events::Event;
use timtapper_prefs::{EVENT_SWISS_ROUNDS, TOPS_OPEN};
use timtapper_standings::MAX_ROUNDS;
use timtapper_stats::History;
use timtapper_ui_shared::{Reach, SettingsStore, Stepper, Tops, remember_setting, use_appearance, use_services};

use crate::open_rounds::{kept_open_rounds, open_rounds_key};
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
    let mut kept = use_signal(|| settings.get(EVENT_SWISS_ROUNDS));
    let (latest, standings_unread) = match services.read(|store| latest_table(store, id, event.rounds.len())) {
        Ok(latest) => (latest, false),
        Err(error) => {
            tracing::warn!(%error, "standings unreadable: the tops are read from the record alone");
            (None, true)
        }
    };
    let keep = use_callback(move |rounds: usize| {
        let next = rounds_key(
            settings.get(EVENT_SWISS_ROUNDS).as_deref(),
            id,
            Stepped { players, rounds },
        );
        remember_setting(settings.as_ref(), EVENT_SWISS_ROUNDS, &next);
        kept.set(Some(next));
    });
    let rounds = swiss_rounds(&event, kept_rounds(kept.read().as_deref(), id, players));
    let table = latest.as_ref().map(|(round, rows)| (*round, rows.as_slice()));
    let reach = rounds
        .and_then(|n| reach_of(&event, n, table, history.read().as_ref()))
        .map(|reach| Reach {
            standings_unread,
            ..reach
        });
    // with no number from the rules the steps start at the rounds played
    let shown = rounds.unwrap_or_else(|| played(&event).max(1));
    let least = played(&event).max(1);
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

/// The Swiss rounds stepped to on an event, for the players it had then.
#[derive(Clone, Copy)]
struct Stepped {
    players: u32,
    rounds: usize,
}

/// The rounds are kept as one number with the players, `players * ROUNDS_BASE + rounds`.
const ROUNDS_BASE: u32 = 100;

/// The Swiss rounds set on event `id` in `kept` (the open rounds' own format, one number per event) while it had
/// `players`: with another count the rules' number is right again.
fn kept_rounds(kept: Option<&str>, id: i64, players: u32) -> Option<usize> {
    let number = kept_open_rounds(kept, id).first().copied()?;
    let rounds = usize::try_from(number % ROUNDS_BASE).ok()?;
    (number / ROUNDS_BASE == players && (1..=MAX_ROUNDS).contains(&rounds)).then_some(rounds)
}

/// `kept` with event `id` set to `stepped`; a number too big to keep is left out.
fn rounds_key(kept: Option<&str>, id: i64, stepped: Stepped) -> String {
    let rounds = u32::try_from(stepped.rounds).ok();
    let number = rounds.and_then(|rounds| stepped.players.checked_mul(ROUNDS_BASE)?.checked_add(rounds));
    open_rounds_key(kept, id, &number.into_iter().collect())
}

/// Forgets the rounds set on a deleted event: the database gives its id out again.
pub(crate) fn forget_rounds(settings: &dyn SettingsStore, id: i64) {
    let kept = settings.get(EVENT_SWISS_ROUNDS);
    if !kept_open_rounds(kept.as_deref(), id).is_empty() {
        let next = open_rounds_key(kept.as_deref(), id, &std::collections::BTreeSet::new());
        remember_setting(settings, EVENT_SWISS_ROUNDS, &next);
    }
}

#[cfg(test)]
mod tests {
    use timtapper_ui_shared::test_support::Setup;

    use super::{EVENT_SWISS_ROUNDS, SettingsStore as _, Stepped, forget_rounds, kept_rounds, rounds_key};

    fn stepped(players: u32, rounds: usize) -> Stepped {
        Stepped { players, rounds }
    }

    #[test]
    fn the_rounds_set_are_kept_per_event_and_replaced() {
        let kept = rounds_key(None, 7, stepped(300, 10));
        let kept = rounds_key(Some(&kept), 8, stepped(16, 4));
        let kept = rounds_key(Some(&kept), 7, stepped(300, 9));
        assert_eq!(kept_rounds(Some(&kept), 7, 300), Some(9));
        assert_eq!(kept_rounds(Some(&kept), 8, 16), Some(4));
        assert_eq!(kept_rounds(Some(&kept), 9, 16), None);
        assert_eq!(kept_rounds(Some("7:1699"), 7, 16), None, "more rounds than any event");
    }

    #[test]
    fn another_player_count_brings_the_rules_number_back() {
        let kept = rounds_key(None, 7, stepped(16, 4));
        assert_eq!(kept_rounds(Some(&kept), 7, 64), None);
        assert_eq!(rounds_key(None, 7, stepped(u32::MAX, 4)), "", "too big to keep");
    }

    #[test]
    fn a_deleted_events_rounds_are_forgotten() {
        let settings = Setup::new().settings;
        let kept = rounds_key(Some(&rounds_key(None, 7, stepped(16, 4))), 8, stepped(16, 5));
        settings.set(EVENT_SWISS_ROUNDS, &kept).expect("kept");
        forget_rounds(settings.as_ref(), 7);
        let left = settings.get(EVENT_SWISS_ROUNDS);
        assert_eq!(kept_rounds(left.as_deref(), 7, 16), None);
        assert_eq!(kept_rounds(left.as_deref(), 8, 16), Some(5));
    }
}
