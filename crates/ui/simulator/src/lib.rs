/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/13 19:48:10.788572
+ Revised: 	2026/12/25 18:00:02.137085
*/

//! The Simulator tab. First the quick check: type how many players there are, and every record the event can end on shows
//! the top it makes, the top percentage that is and its ranks (exact, by wins only). Under it, a record so far: step the
//! wins and losses to see which tops it can still reach, as an event's own screen shows them. The field size, the rounds
//! and the record are remembered.

mod controls;
mod fields;
mod finish;
mod record;
mod steppers;
mod table;

use dioxus::prelude::*;
use timtapper_events::{COUNT_MAX, Refusal, StoreError};
use timtapper_i18n::fill;
use timtapper_prefs::{SIMULATOR_PLAYERS, SIMULATOR_RECORD, SIMULATOR_ROUNDS};
use timtapper_standings::{Ask, Race, format_for, general_chance};
use timtapper_ui_shared::{
    CountText, Reach, Section, SettingsStore, Tops, not_whole_count, read_count, remember_setting, show_text_in_field,
    store_error_sentence, use_appearance, use_history, use_notifier, use_services,
};

pub use record::{Side, SimRecord};

use crate::controls::{RoundsField, kept_rounds};
use crate::finish::finishes;
use crate::{steppers::Steppers, table::RecordTable};

/// The Simulator tab's stylesheet; the shell loads it up front, so the tab never shows unstyled.
pub const SIMULATOR_CSS: Asset = asset!("/assets/simulator.css");

/// The field size kept in `settings`: `None` when unset or not a count of players.
fn kept_players(settings: &dyn SettingsStore) -> Option<u32> {
    match typed_players(&settings.get(SIMULATOR_PLAYERS)?) {
        Typed::Count(n) => Some(n),
        Typed::Empty | Typed::TooBig | Typed::NotCount => None,
    }
}

/// The record the tab was left on; none (no wins, no losses) for a first run or a value that no longer reads.
fn kept_record(settings: &dyn SettingsStore) -> SimRecord {
    settings
        .get(SIMULATOR_RECORD)
        .as_deref()
        .and_then(SimRecord::parse)
        .unwrap_or_default()
}

/// The field this tab's player count is typed in.
const PLAYERS_FIELD: &str = "[data-testid=\"sim-players\"]";

/// What the player-count field holds as typed.
#[derive(Debug, PartialEq, Eq)]
enum Typed {
    /// Left empty: no field size.
    Empty,
    /// A count from 1 up.
    Count(u32),
    /// More than [`COUNT_MAX`] players, or digits too big for any count: the event's own refusal.
    TooBig,
    /// Anything else (0, a negative, a fraction, text): not a count from 1 up.
    NotCount,
}

/// The field as typed: the count rules every count field shares, with 0 refused as well (a field of no players) and
/// a count above [`COUNT_MAX`] refused as the event's players are.
fn typed_players(text: &str) -> Typed {
    match read_count(text) {
        CountText::Cleared => Typed::Empty,
        CountText::Number(n) if (1..=COUNT_MAX).contains(&n) => Typed::Count(n),
        CountText::Number(n) if n > COUNT_MAX => Typed::TooBig,
        CountText::TooBig => Typed::TooBig,
        CountText::Number(_) | CountText::NotWhole => Typed::NotCount,
    }
}

/// The notice for a player count that was refused: its own sentence for a count too big, and the "whole number from
/// 1 up" one for anything else.
fn refusal_sentence(typed: &Typed) -> Option<fn(timtapper_i18n::Translate<'_>) -> String> {
    match typed {
        Typed::Empty | Typed::Count(_) => None,
        Typed::TooBig => Some(too_many_players),
        Typed::NotCount => Some(not_whole_count),
    }
}

/// The event's sentence for more players than a field can hold.
fn too_many_players(tr: timtapper_i18n::Translate<'_>) -> String {
    store_error_sentence(&StoreError::Refused(Refusal::InvalidPlayers), tr)
}

/// The field size as typed: a count is kept and shown at once; anything else is refused with a notice, and the field
/// shows the kept size again, in place. A new size goes back to the rules' `rounds`.
fn use_players_typed(mut players: Signal<Option<u32>>, mut rounds: Signal<Option<usize>>) -> Callback<String> {
    let services = use_services();
    let appearance = use_appearance();
    let notifier = use_notifier();
    use_callback(move |text: String| {
        let typed = typed_players(&text);
        if let Some(why) = refusal_sentence(&typed) {
            tracing::warn!("a player count that is not kept was refused");
            notifier.error(appearance.with_tr(why));
            let kept = *players.peek();
            show_text_in_field(PLAYERS_FIELD, &kept.map(|n| n.to_string()).unwrap_or_default());
            return;
        }
        let count = match typed {
            Typed::Count(n) => Some(n),
            _ => None,
        };
        remember_setting(
            services.settings.as_ref(),
            SIMULATOR_PLAYERS,
            &count.map(|n| n.to_string()).unwrap_or_default(),
        );
        if count != *players.peek() {
            // rounds typed for another field size would quietly give wrong records for this one
            remember_setting(services.settings.as_ref(), SIMULATOR_ROUNDS, "");
            rounds.set(None);
        }
        players.set(count);
    })
}

/// The Simulator tab's body.
#[component]
pub fn SimulatorTab() -> Element {
    let appearance = use_appearance();
    let services = use_services();
    let tr = |s: &str| appearance.tr(s);
    let players = use_signal(|| kept_players(services.settings.as_ref()));
    let typed_rounds = use_signal(|| kept_rounds(services.settings.as_ref()));
    let type_players = use_players_typed(players, typed_rounds);
    let field = players().map(|n| n.to_string()).unwrap_or_default();
    let usual = players().and_then(format_for).map(|format| format.rounds);
    let rounds = typed_rounds().or(usual);
    rsx! {
        document::Stylesheet { href: SIMULATOR_CSS }
        div { class: "sim-event",
            label { class: "field", "data-testid": "sim-players",
                span { class: "field-label", {tr("Players")} }
                // text, not a number field: a number field reads "1e" or "-" as no value, which would clear the size silently
                input { r#type: "text", inputmode: "numeric", value: "{field}", "aria-label": tr("Players"),
                    onchange: move |e| type_players.call(e.value()) }
            }
            RoundsField { rounds: typed_rounds, usual }
        }
        match (players(), rounds) {
            (None, _) => rsx! {
                p { class: "text", "data-testid": "sim-prompt",
                    {tr("Type how many players there are to see where each record finishes.")}
                }
            },
            (Some(_), None) => rsx! {
                p { class: "text", "data-testid": "sim-prompt",
                    {tr("The rules give no number of rounds for this many players. Type the rounds.")}
                }
            },
            (Some(players), Some(rounds)) => rsx! { Finishes { players, rounds } },
        }
    }
}

/// The two answers for an event of `rounds` rounds among `players`: every record's finish, and a record so far.
#[component]
fn Finishes(players: u32, rounds: usize) -> Element {
    let appearance = use_appearance();
    let whole = finishes(Race {
        players,
        rounds,
        played: 0,
        wins: 0,
    });
    let Some(outlook) = whole else {
        return rsx! {
            p { class: "text", role: "status", "data-testid": "sim-no-answer",
                {appearance.with_tr(|t| fill(
                    &t("{rounds} rounds can't be worked out for {n} players. Try fewer rounds or another field size."),
                    &[("rounds", &rounds.to_string()), ("n", &players.to_string())],
                ))}
            }
        };
    };
    rsx! {
        RecordTable { players, rounds, outlook }
        SoFar { players, rounds }
    }
}

/// A record so far, stepped, and the tops it can still reach.
#[component]
fn SoFar(players: u32, rounds: usize) -> Element {
    let appearance = use_appearance();
    let services = use_services();
    let history = use_history();
    let mut record = use_signal(|| kept_record(services.settings.as_ref()));
    let settings = services.settings.clone();
    let choose = use_callback(move |next: SimRecord| {
        remember_setting(settings.as_ref(), SIMULATOR_RECORD, &next.key());
        record.set(next);
    });
    let current = record();
    let race = Race {
        players,
        rounds,
        played: current.rounds(),
        wins: current.wins,
    };
    let overall = history.read().as_ref().map(|h| h.overall);
    let reach = finishes(race).map(|outlook| Reach {
        ask: Ask {
            race,
            table: None,
            chances: vec![overall.map_or(0.5, |o| general_chance(o.wins, o.games()))],
        },
        outlook,
        overall,
        standings_unread: false,
        against: None,
    });
    rsx! {
        Section { title: appearance.tr("From a record so far") }
        Steppers { record: current, rounds, on_change: choose }
        match reach {
            Some(reach) => rsx! { div { class: "card", Tops { reach } } },
            None => rsx! {
                p { class: "text", role: "status", "data-testid": "sim-no-record",
                    {appearance.tr("This record can't happen in this event.")}
                }
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use dioxus::prelude::*;
    use timtapper_ui_shared::test_support::{Harness, Setup, render, render_with};

    use super::{SimulatorTab, Typed, kept_players, typed_players, use_players_typed};

    /// Settings kept in memory.
    #[derive(Default)]
    struct Memory(std::cell::RefCell<std::collections::BTreeMap<String, String>>);

    impl timtapper_ui_shared::SettingsStore for Memory {
        fn get(&self, key: &str) -> Option<String> {
            self.0.borrow().get(key).cloned()
        }

        fn set(&self, key: &str, value: &str) -> Result<(), String> {
            self.0.borrow_mut().insert(key.into(), value.into());
            Ok(())
        }
    }

    #[test]
    fn a_count_from_one_up_or_an_empty_field_is_kept() {
        assert_eq!(typed_players("4"), Typed::Count(4));
        assert_eq!(typed_players(" 12 "), Typed::Count(12));
        assert_eq!(typed_players(""), Typed::Empty);
    }

    #[test]
    fn zero_a_negative_or_a_fraction_is_not_a_count() {
        for text in ["0", "-3", "2.5", "x", "+4"] {
            assert_eq!(typed_players(text), Typed::NotCount, "{text}");
        }
    }

    #[test]
    fn a_count_above_the_event_limit_or_too_big_for_any_count_is_too_big() {
        assert_eq!(typed_players("100000"), Typed::Count(100_000));
        for text in ["100001", "4294967295", "99999999999"] {
            assert_eq!(typed_players(text), Typed::TooBig, "{text}");
        }
    }

    #[test]
    fn a_kept_size_is_read_as_a_typed_one() {
        let kept = |text: &str| {
            let settings = Memory::default();
            timtapper_ui_shared::SettingsStore::set(&settings, timtapper_prefs::SIMULATOR_PLAYERS, text).expect("set");
            kept_players(&settings)
        };
        assert_eq!(kept("12"), Some(12));
        assert_eq!(kept("+4"), None, "a sign is not a count, as when typed");
        assert_eq!(kept("0"), None);
        assert_eq!(kept("99999999999"), None);
    }

    #[test]
    fn a_size_too_big_is_refused_with_the_events_sentence() {
        let html = render_with(
            typing,
            Scene {
                setup: Setup::new(),
                text: "99999999999",
            },
        );
        assert!(
            html.contains("players must be a whole number from 1 to 100000"),
            "{html}"
        );
        assert!(!html.contains("type a whole number from 1 up"), "{html}");
        assert!(html.contains("data-testid=\"kept\">Some(4)<"), "{html}");
    }

    #[derive(Clone, PartialEq)]
    struct Scene {
        setup: Setup,
        text: &'static str,
    }

    /// Types `text` into the field of a tab whose size is 4, once on the first render; shows the size kept.
    #[component]
    fn Types(text: &'static str) -> Element {
        let players = use_signal(|| Some(4_u32));
        let typed = use_players_typed(players, use_signal(|| None));
        use_hook(move || typed.call(text.to_owned()));
        let kept = players();
        rsx! { span { "data-testid": "kept", "{kept:?}" } }
    }

    fn typing(scene: Scene) -> Element {
        rsx! { Harness { setup: scene.setup, Types { text: scene.text } } }
    }

    #[test]
    fn a_zero_is_refused_with_a_notice_and_the_size_kept() {
        let html = render_with(
            typing,
            Scene {
                setup: Setup::new(),
                text: "0",
            },
        );
        assert!(
            html.contains("Not saved: type a whole number from 1 up, or leave the field empty"),
            "{html}"
        );
        assert!(html.contains("data-testid=\"kept\">Some(4)<"), "{html}");
    }

    #[test]
    fn a_half_typed_size_is_refused_with_the_size_kept_not_cleared() {
        for text in ["1e", "-"] {
            let html = render_with(
                typing,
                Scene {
                    setup: Setup::new(),
                    text,
                },
            );
            assert!(html.contains("data-testid=\"kept\">Some(4)<"), "{text}: {html}");
            assert!(
                html.contains("Not saved: type a whole number from 1 up"),
                "{text}: {html}"
            );
        }
    }

    #[test]
    fn a_stepper_at_its_limit_keeps_the_default_cursor_over_the_button_rule() {
        let css = include_str!("../../shared/assets/shared.css");
        assert!(css.contains(".stepper button.at-limit { cursor: default; }"), "{css}");
        assert!(css.contains(".stepper button {"), "{css}");
    }

    #[test]
    fn the_size_is_a_text_field_with_a_numeric_keyboard_not_a_number_field() {
        let html = render(|| rsx! { Harness { setup: Setup::new(), SimulatorTab {} } });
        assert!(html.contains("inputmode=\"numeric\""), "{html}");
        assert!(html.contains("type=\"text\""), "{html}");
        assert!(!html.contains("type=\"number\""), "{html}");
    }

    #[test]
    fn a_count_is_kept_without_a_notice() {
        let html = render_with(
            typing,
            Scene {
                setup: Setup::new(),
                text: "12",
            },
        );
        assert!(html.contains("data-testid=\"kept\">Some(12)<"), "{html}");
        assert!(!html.contains("Not saved"), "{html}");
    }
}
