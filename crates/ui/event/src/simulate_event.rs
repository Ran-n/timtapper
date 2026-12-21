/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 18:00:00.000000
+ Revised: 	2026/12/21 15:20:58.792558
*/

//! "Simulate this event": opens the rank simulator with this event's field size, its Swiss rounds and cut (the manual's
//! table for the field size: TCG+'s own round count isn't kept), and the record so far. The simulator reads the same
//! settings it keeps, so the values are the ones it would have kept had they been typed there.

use dioxus::prelude::*;
use timtapper_events::{Event, GameResult, Kind, Round};
use timtapper_prefs::{SIMULATOR_CUT, SIMULATOR_PLAYERS, SIMULATOR_RECORD, SIMULATOR_ROUNDS};
use timtapper_standings::format_for;
use timtapper_ui_shared::{SIMULATOR_PATH, SettingsStore, remember_setting, use_appearance, use_services};

/// What the simulator is asked about: the field size, its rounds and cut, and the Swiss record so far.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prefill {
    /// Players in the field.
    pub players: u32,
    /// Swiss rounds.
    pub rounds: usize,
    /// The top cut's size, `0` for none.
    pub cut: u32,
    /// Swiss wins and losses so far; `None` when no Swiss round has a result yet.
    pub record: Option<(usize, usize)>,
}

impl Prefill {
    /// What the simulator needs for `event`; `None` without a field size, or for a field the manual's table doesn't
    /// give rounds for.
    #[must_use]
    pub fn of(event: &Event) -> Option<Self> {
        let players = event.players?;
        let table = format_for(players)?;
        let (wins, losses) = swiss_record(event);
        Some(Self {
            players,
            rounds: table.rounds,
            cut: table.cut.unwrap_or(0),
            record: (wins + losses > 0).then_some((wins, losses)),
        })
    }

    /// The settings the simulator reads, as the simulator keeps them: the record is kept only when there is one.
    fn settings(&self) -> Vec<(&'static str, String)> {
        let mut kept = vec![
            (SIMULATOR_PLAYERS, self.players.to_string()),
            (SIMULATOR_ROUNDS, self.rounds.to_string()),
            (SIMULATOR_CUT, self.cut.to_string()),
        ];
        if let Some((wins, losses)) = self.record {
            kept.push((SIMULATOR_RECORD, format!("{wins}-{losses}")));
        }
        kept
    }

    /// Keeps the values in `settings`, each one as the simulator reads it.
    fn save(&self, settings: &dyn SettingsStore) {
        for (key, value) in self.settings() {
            remember_setting(settings, key, &value);
        }
    }
}

/// Swiss wins and losses of `event` (byes are wins, top-cut rounds don't count, rounds without a result aren't
/// counted).
fn swiss_record(event: &Event) -> (usize, usize) {
    event
        .rounds
        .iter()
        .filter(|r| r.kind != Kind::TopCut)
        .filter_map(Round::result)
        .fold((0, 0), |(wins, losses), result| match result {
            GameResult::Win => (wins + 1, losses),
            GameResult::Loss => (wins, losses + 1),
        })
}

/// The button that saves the prefill and opens the simulator; nothing when the event has no field size.
#[component]
pub fn SimulateEvent(event: Event) -> Element {
    let services = use_services();
    let appearance = use_appearance();
    let Some(prefill) = Prefill::of(&event) else {
        return rsx! {};
    };
    rsx! {
        button { class: "text-button", "data-testid": "simulate-event",
            onclick: move |_| {
                prefill.save(services.settings.as_ref());
                navigator().push(SIMULATOR_PATH);
            },
            {appearance.tr("Simulate this event")}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Prefill, swiss_record};
    use crate::fixtures::{manual_event, tcg_event};

    #[test]
    fn a_field_size_gives_the_manual_rounds_and_cut() {
        let mut event = manual_event();
        event.players = Some(64);
        let prefill = Prefill::of(&event).expect("a prefill");
        assert_eq!((prefill.rounds, prefill.cut), (6, 8), "{prefill:?}");
        assert_eq!(prefill.record, None, "no Swiss result yet");
    }

    #[test]
    fn no_field_size_gives_nothing_to_prefill() {
        let mut event = tcg_event();
        event.players = None;
        assert_eq!(Prefill::of(&event), None);
    }

    #[test]
    fn a_round_without_a_result_is_not_in_the_record() {
        assert_eq!(swiss_record(&tcg_event()), (0, 0));
    }

    #[test]
    fn the_prefill_keeps_the_record_only_when_there_is_one() {
        let mut prefill = Prefill {
            players: 32,
            rounds: 5,
            cut: 0,
            record: None,
        };
        assert_eq!(prefill.settings().len(), 3);
        prefill.record = Some((2, 1));
        let kept = prefill.settings();
        assert_eq!(kept.len(), 4);
        assert_eq!(kept.last().map(|(_, v)| v.as_str()), Some("2-1"));
    }
}
