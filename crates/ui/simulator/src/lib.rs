/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/13 19:48:10.788572
+ Revised: 	2026/12/24 19:27:48.195617
*/

//! The Simulator tab: type how many players there are and step a Swiss record (4-1, 3-3 …); it shows the top that
//! record finishes in and the best and worst ranks it can still finish at (exact, by wins only), and every record of
//! as many rounds, best first, the one asked about marked (tap one to ask about it). The field size and the record
//! are remembered.

mod answer;
mod controls;
mod fields;
mod finish;
mod outcome;
mod record;
mod steppers;
mod table;

use dioxus::prelude::*;
use timtapper_events::{COUNT_MAX, Projection, Refusal, StoreError};
use timtapper_i18n::{fill, ranks_label, simulated_top};
use timtapper_prefs::{SIMULATOR_CUT, SIMULATOR_PLAYERS, SIMULATOR_RECORD, SIMULATOR_ROUNDS, SIMULATOR_TARGET};
use timtapper_standings::{Race, format_for};
use timtapper_ui_shared::{
    CountText, SettingsStore, not_whole_count, read_count, remember_setting, show_text_in_field, store_error_sentence,
    use_appearance, use_notifier, use_services,
};

pub use record::{Side, SimRecord};

use crate::answer::Answer;
use crate::controls::{Defaults, Limits, kept};
use crate::fields::{cut_typed, rounds_typed, target_typed};
use crate::finish::finish_of;
use crate::outcome::assess;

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
/// shows the kept size again, in place.
fn use_players_typed(mut players: Signal<Option<u32>>) -> Callback<String> {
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
    let mut record = use_signal(|| kept_record(services.settings.as_ref()));
    let settings = services.settings.clone();
    let choose = use_callback(move |next: SimRecord| {
        remember_setting(settings.as_ref(), SIMULATOR_RECORD, &next.key());
        record.set(next);
    });
    let type_players = use_players_typed(players);
    let field = players().map(|n| n.to_string()).unwrap_or_default();
    let current = record();
    let rounds = use_signal(|| kept(services.settings.as_ref(), SIMULATOR_ROUNDS, rounds_typed));
    let cut = use_signal(|| kept(services.settings.as_ref(), SIMULATOR_CUT, cut_typed));
    let target = use_signal(|| kept(services.settings.as_ref(), SIMULATOR_TARGET, target_typed));
    let table = players().and_then(format_for);
    let defaults = Defaults {
        rounds: table.map(|f| f.rounds),
        cut: table.and_then(|f| f.cut),
    };
    let cut_now = cut().unwrap_or(defaults.cut);
    let target_now = target().or(cut_now);
    let race = rounds().or(defaults.rounds).zip(players()).map(|(total, field)| Race {
        players: field,
        rounds: total,
        played: current.rounds(),
        wins: current.wins,
    });
    let answer = race.and_then(|r| assess(r, cut_now, target_now).map(|a| (a, r)));
    // the record's own finish (and the records of as many rounds) only once it is final: with rounds still to play,
    // the answer is the one that holds, and a card treating the record as final contradicted it
    let last = race.is_none_or(|r| current.rounds() >= r.rounds);
    let result = players().filter(|_| last).and_then(|n| finish_of(n, current));
    let nothing = answer.is_none() && result.is_none();
    rsx! {
        document::Stylesheet { href: SIMULATOR_CSS }
        label { class: "field", "data-testid": "sim-players",
            span { class: "field-label", {tr("Players")} }
            // text, not a number field: a number field reads "1e" or "-" as no value, which would clear the size silently
            input { r#type: "text", inputmode: "numeric", value: "{field}", "aria-label": tr("Players"),
                onchange: move |e| type_players.call(e.value()) }
        }
        Limits { rounds, cut, target, defaults }
        Steppers { record: current, on_change: choose }
        if let Some((assessment, race)) = answer {
            Answer { assessment, race }
        }
        if let Some(projection) = result {
            Projected { projection, record: current, on_pick: choose }
        }
        if let Some(field) = players() {
            if nothing {
                p { class: "text", role: "status", "data-testid": "sim-no-answer",
                    {appearance.with_tr(|t| fill(
                        &t("This record can't be worked out for {n} players. Try fewer rounds or another field size."),
                        &[("n", &field.to_string())],
                    ))}
                }
            }
        } else {
            p { class: "text", "data-testid": "sim-prompt",
                {tr("Type how many players there are to see where each record finishes.")}
            }
        }
    }
}

/// What a record finishes as in a field: its top and ranks, every record of the same rounds, and the note on the
/// tiebreakers.
#[component]
fn Projected(projection: Projection, record: SimRecord, on_pick: Callback<SimRecord>) -> Element {
    let appearance = use_appearance();
    let tr = |s: &str| appearance.tr(s);
    rsx! {
        div { class: "card sim-result", "data-testid": "sim-result",
            span { class: "muted", "{record.key()}" }
            span { class: "sim-top", "data-testid": "sim-top", {appearance.with_tr(|t| simulated_top(t, projection))} }
            span { class: "text", "data-testid": "sim-ranks", {appearance.with_tr(|t| ranks_label(t, projection))} }
        }
        RecordTable { players: projection.players, record, on_pick }
        p { class: "text sim-note", {tr("By wins only: the best and worst rank still possible, as tiebreakers aren't known.")} }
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
        let typed = use_players_typed(players);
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
        let css = include_str!("../assets/simulator.css");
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
