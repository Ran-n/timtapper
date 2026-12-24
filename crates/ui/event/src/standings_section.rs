/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 17:00:00.000000
+ Revised: 	2026/12/25 00:04:28.831710
*/

//! The Standings section of a linked event: Bandai TCG+'s table after a round, a round picker when more than one
//! round's table is stored, and the table of the picked round. Collapsed until opened; the open state and the picked
//! round are remembered between runs. Names are shown, never logged.

use dioxus::prelude::*;
use timtapper_events::StoreError;
use timtapper_i18n::fill;
use timtapper_prefs::{STANDINGS_OPEN, STANDINGS_ROUND};
use timtapper_ui_shared::{Appearance, read_error_sentence, remember_setting, use_appearance, use_services};

use crate::standings_read::{Round, latest_table, tabled_rounds};
use crate::standings_table::Table;
use crate::tcg::{Provenance, TcgTag};

/// The Standings section of event `event_id`, which has `rounds` Swiss rounds; nothing when no table is stored.
#[component]
pub fn StandingsSection(event_id: i64, rounds: usize) -> Element {
    let services = use_services();
    let appearance = use_appearance();
    let mut open = use_signal(|| is_true(services.settings.get(STANDINGS_OPEN).as_deref()));
    match services.read(|store| latest_table(store, event_id, rounds)) {
        Ok(None) => return rsx! {},
        Ok(Some(_)) => {}
        Err(error) => return unreadable(&error, &appearance),
    }
    let toggle = {
        let settings = services.settings.clone();
        move |_| {
            let now = !open();
            remember_setting(settings.as_ref(), STANDINGS_OPEN, if now { "true" } else { "false" });
            open.set(now);
        }
    };
    rsx! {
        div { class: "standings-section", "data-testid": "standings",
            button { class: "standings-toggle", "aria-expanded": "{open()}", "data-testid": "standings-toggle", onclick: toggle,
                span { class: "heavy", {appearance.tr("Standings")} }
                TcgTag { provenance: Provenance::TcgPlus }
                span { class: "chevron", "aria-hidden": "true", if open() { "▾" } else { "▸" } }
            }
            if open() {
                Opened { event_id, rounds }
            }
        }
    }
}

/// Whether a stored flag reads as on.
pub(crate) fn is_true(stored: Option<&str>) -> bool {
    stored == Some("true")
}

/// The section's text when the store can't be read: why, in words; the failure is logged.
pub(crate) fn unreadable(error: &StoreError, appearance: &Appearance) -> Element {
    tracing::error!(error = %error, "standings unreadable");
    let sentence = appearance.with_tr(|t| read_error_sentence(error, t));
    rsx! { p { class: "text muted", "data-testid": "standings-error", "{sentence}" } }
}

/// The open section: the round picker and the table of the picked round.
#[component]
fn Opened(event_id: i64, rounds: usize) -> Element {
    let services = use_services();
    let appearance = use_appearance();
    // the settings only keep the choice: the signal is what draws the table again
    let picked = use_signal(|| {
        let kept = services.settings.get(STANDINGS_ROUND);
        kept.and_then(|t| t.parse::<Round>().ok())
    });
    let tabled = match services.read(|store| tabled_rounds(store, event_id, rounds)) {
        Ok(list) => list,
        Err(error) => return unreadable(&error, &appearance),
    };
    let Some(shown) = picked().filter(|r| tabled.contains(r)).or(tabled.last().copied()) else {
        return rsx! {};
    };
    rsx! {
        if tabled.len() > 1 {
            RoundPicker { rounds: tabled, shown, picked }
        }
        Table { event_id, round: shown }
    }
}

/// One button per round with a stored table; the `shown` one is marked. A tap shows its round and remembers it.
#[component]
fn RoundPicker(rounds: Vec<Round>, shown: Round, picked: Signal<Option<Round>>) -> Element {
    let services = use_services();
    let appearance = use_appearance();
    rsx! {
        div { class: "row standings-rounds", role: "group", "aria-label": appearance.tr("Standings"),
            for round in rounds {
                button {
                    class: if round == shown { "chip selected" } else { "chip" },
                    "aria-current": "{round == shown}",
                    "data-testid": "standings-round-{round}",
                    onclick: {
                        let settings = services.settings.clone();
                        move |_| {
                            let mut picked = picked;
                            picked.set(Some(round));
                            remember_setting(settings.as_ref(), STANDINGS_ROUND, &round.to_string());
                        }
                    },
                    {fill(&appearance.tr("R{round_no}"), &[("round_no", &round.to_string())])}
                }
            }
        }
    }
}
