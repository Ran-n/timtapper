/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/13 19:48:10.788572
+ Revised: 	2026/12/15 13:00:50.531015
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
use timtapper_ui_shared::{SettingsStore, remember_setting, use_appearance, use_services};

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

/// The field size as typed: kept (none when it isn't a count of players) and shown at once.
fn use_players_typed(mut players: Signal<Option<u32>>) -> Callback<String> {
    let services = use_services();
    use_callback(move |text: String| {
        let count = text.trim().parse::<u32>().ok().filter(|n| *n > 0);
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
            input { r#type: "number", inputmode: "numeric", min: "1", value: "{field}", "aria-label": tr("Players"),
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
