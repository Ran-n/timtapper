/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/13 19:48:10.788572
+ Revised: 	2026/12/15 21:09:47.057714
*/

//! The Simulator tab: type how many players there are and step a Swiss record (4-1, 3-3 …); it shows the top that
//! record finishes in and the ranks it stands for (`timtapper_events::standing`, by wins only), and every record of
//! as many rounds, best first, the one asked about marked (tap one to ask about it). The field size and the record
//! are remembered.

mod record;
mod steppers;
mod table;

use dioxus::prelude::*;
use timtapper_events::{Projection, standing};
use timtapper_i18n::{ranks_label, simulated_top};
use timtapper_prefs::{SIMULATOR_PLAYERS, SIMULATOR_RECORD};
use timtapper_ui_shared::{
    CountText, SettingsStore, not_whole_count, read_count, remember_setting, show_text_in_field, use_appearance,
    use_notifier, use_services,
};

pub use record::{Side, SimRecord};

use crate::{steppers::Steppers, table::RecordTable};

/// The Simulator tab's stylesheet; the shell loads it up front, so the tab never shows unstyled.
pub const SIMULATOR_CSS: Asset = asset!("/assets/simulator.css");

/// The field size kept in `settings`: `None` when unset or not a count of players.
fn kept_players(settings: &dyn SettingsStore) -> Option<u32> {
    settings.get(SIMULATOR_PLAYERS)?.trim().parse().ok().filter(|n| *n > 0)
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
    /// Anything else (0, a negative, a fraction, text): refused.
    Refused,
}

/// The field as typed: the count rules every count field shares, with 0 refused as well (a field of no players).
fn typed_players(text: &str) -> Typed {
    match read_count(text) {
        CountText::Cleared => Typed::Empty,
        CountText::Number(n) if n > 0 => Typed::Count(n),
        CountText::Number(_) | CountText::TooBig | CountText::NotWhole => Typed::Refused,
    }
}

/// The field size as typed: a count is kept and shown at once; anything else is refused with a notice, and the field
/// shows the kept size again, in place.
fn use_players_typed(mut players: Signal<Option<u32>>) -> Callback<String> {
    let services = use_services();
    let appearance = use_appearance();
    let notifier = use_notifier();
    use_callback(move |text: String| {
        let count = match typed_players(&text) {
            Typed::Empty => None,
            Typed::Count(n) => Some(n),
            Typed::Refused => {
                tracing::warn!("a player count that is not a count was not kept");
                notifier.error(appearance.with_tr(not_whole_count));
                let kept = *players.peek();
                show_text_in_field(PLAYERS_FIELD, &kept.map(|n| n.to_string()).unwrap_or_default());
                return;
            }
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
    let result = players().and_then(|n| standing(n, current.rounds(), current.wins));
    rsx! {
        document::Stylesheet { href: SIMULATOR_CSS }
        label { class: "field", "data-testid": "sim-players",
            span { class: "field-label", {tr("Players")} }
            // text, not a number field: a number field reads "1e" or "-" as no value, which would clear the size silently
            input { r#type: "text", inputmode: "numeric", value: "{field}", "aria-label": tr("Players"),
                onchange: move |e| type_players.call(e.value()) }
        }
        Steppers { record: current, on_change: choose }
        if let Some(projection) = result {
            Projected { projection, record: current, on_pick: choose }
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
        p { class: "text sim-note", {tr("By wins only: tiebreakers aren't known, so the ranks are an estimate.")} }
    }
}

#[cfg(test)]
mod tests {
    use dioxus::prelude::*;
    use timtapper_ui_shared::test_support::{Harness, Setup, render, render_with};

    use super::{SimulatorTab, Typed, typed_players, use_players_typed};

    #[test]
    fn a_count_from_one_up_or_an_empty_field_is_kept() {
        assert_eq!(typed_players("4"), Typed::Count(4));
        assert_eq!(typed_players(" 12 "), Typed::Count(12));
        assert_eq!(typed_players(""), Typed::Empty);
    }

    #[test]
    fn zero_a_negative_or_a_fraction_is_refused() {
        for text in ["0", "-3", "2.5", "x"] {
            assert_eq!(typed_players(text), Typed::Refused, "{text}");
        }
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
