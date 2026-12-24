/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 04:55:00.000000
+ Revised: 	2026/12/25 00:04:31.459490
*/

//! The Upcoming tab (item 55): the One Piece events TCG+ lists over the next four weeks near the store the search is
//! centred on, with the radius and the store choice saved as they change. The list is read behind the screen's
//! loading line; a refusal is shown in words, never swallowed.

use std::rc::Rc;

use dioxus::prelude::*;
use timtapper_i18n::{Lang, fill};
use timtapper_tcg_import::ImportReason;
use timtapper_ui_shared::{Dropdown, use_appearance};

use crate::entry_panel::EntryPanel;
use crate::port::{TcgPlusPort, port};
use crate::upcoming::{Price, RADII, UpcomingRow, UpcomingState, UpcomingView};
use crate::withdraw_panel::{Outcome as Withdrawal, WithdrawPanel};

/// The tab's data as it stands: being read, read, or refused for a reason.
#[derive(Clone, PartialEq)]
enum Load {
    /// Being read from TCG+.
    Loading,
    /// The view, read; with the reason when reading it again failed.
    Ready(UpcomingView, Option<ImportReason>),
    /// Refused: the reason is shown in words.
    Failed(ImportReason),
}

/// The fee in the locale's way: "€7.00" in English, "7,00 €" in Spanish and Galician, other currencies by their code.
#[must_use]
pub fn fee_text(price: &Price, lang: Lang) -> String {
    let whole = price.minor / 100;
    let cents = (price.minor % 100).abs();
    let english = matches!(lang, Lang::En);
    let amount = format!("{whole}{}{cents:02}", if english { "." } else { "," });
    match (price.currency.as_str(), english) {
        ("EUR", true) => format!("€{amount}"),
        ("EUR", false) => format!("{amount} €"),
        (code, _) => format!("{amount} {code}"),
    }
}

/// The start as the row shows it: `YYYY-MM-DD HH:MM`, the wall time TCG+ gives.
#[must_use]
pub fn when_of(starts: &str) -> String {
    starts.replacen('T', " ", 1).chars().take(16).collect()
}

/// The view after a read: a failed one keeps the list that was read before, with the reason over it, so a panel open
/// on a row (and what it says of an entry just sent) stays.
fn after_read(before: &Load, read: Result<UpcomingView, ImportReason>) -> Load {
    match (read, before) {
        (Ok(view), _) => Load::Ready(view, None),
        (Err(reason), Load::Ready(view, _)) => Load::Ready(view.clone(), Some(reason)),
        (Err(reason), _) => Load::Failed(reason),
    }
}

/// The view read behind the tab: once on open, again after each change of the store or the radius.
/// The view, and the last ask (a count of `reload`) that TCG+ answered.
fn use_upcoming(port: Rc<dyn TcgPlusPort>, reload: Signal<u64>) -> (Signal<Load>, Signal<Option<u64>>) {
    let mut load = use_signal(|| Load::Loading);
    let mut answered = use_signal(|| None);
    use_effect(move || {
        let asked = reload();
        let port = Rc::clone(&port);
        spawn(async move {
            let read = port.upcoming().await;
            if let Err(reason) = &read {
                tracing::warn!(?reason, "TCG+ upcoming events not read");
            }
            // a later choice asked again: its answer is the one to show, whichever comes last
            if *reload.peek() == asked {
                let before = *answered.peek();
                answered.set(read.as_ref().map_or(before, |_| Some(asked)));
                let next = after_read(&load.peek(), read);
                load.set(next);
            }
        });
    });
    (load, answered)
}

/// The Upcoming tab: loading, refused, or the search's result with its choices.
#[component]
pub fn UpcomingTab() -> Element {
    let Some(port) = port() else {
        return rsx! {};
    };
    let appearance = use_appearance();
    let reload = use_signal(|| 0_u64);
    let (load, answered) = use_upcoming(Rc::clone(&port), reload);
    let current_list = answered() == Some(reload());
    let current = load.read().clone();
    let body = match current {
        Load::Loading => rsx! {
            p { class: "text", role: "status", {appearance.tr("Searching TCG+…")} }
        },
        Load::Failed(reason) => rsx! { NotRead { reason, reload } },
        Load::Ready(view, failed) => rsx! {
            if let Some(reason) = failed {
                NotRead { reason, reload }
            }
            Choices { view: view.clone(), reload }
            Rows { view, reload, current: current_list }
        },
    };
    rsx! {
        section { class: "upcoming", "data-testid": "tcg-plus-upcoming", {body} }
    }
}

/// Why the events couldn't be read, and **Try again**.
#[component]
fn NotRead(reason: ImportReason, reload: Signal<u64>) -> Element {
    let appearance = use_appearance();
    let why = appearance.with_tr(|tr| reason.call_label(tr));
    rsx! {
        p { class: "text error", role: "alert", "data-testid": "tcg-plus-upcoming-error",
            {appearance.tr("Could not read upcoming events from TCG+.")} " " "{why}"
        }
        button { class: "text-button", "data-testid": "tcg-plus-upcoming-again", onclick: move |_| reload.with_mut(|n| *n += 1),
            {appearance.tr("Try again")}
        }
    }
}

/// The store and radius choices. Each change is saved by the port and the view is read again.
#[component]
fn Choices(view: UpcomingView, reload: Signal<u64>) -> Element {
    let Some(port) = port() else {
        return rsx! {};
    };
    let appearance = use_appearance();
    if view.centres.is_empty() {
        return rsx! {
            p { class: "text", "data-testid": "tcg-plus-upcoming-none-played",
                {appearance.tr("Play at a store on TCG+ first: its upcoming events show here.")}
            }
        };
    }
    let chosen = view.chosen.clone().unwrap_or_default();
    let options: Vec<(String, String)> = view
        .centres
        .iter()
        .map(|centre| (centre.store.clone(), centre.store.clone()))
        .collect();
    let km = view.km;
    let port_store = Rc::clone(&port);
    let port_km = Rc::clone(&port);
    rsx! {
        div { class: "upcoming-choices",
            Dropdown {
                label: appearance.tr("Search around"),
                value: chosen,
                options,
                testid: "tcg-plus-upcoming-store",
                on_change: move |store: String| {
                    port_store.choose_upcoming_store(store);
                    reload.with_mut(|n| *n += 1);
                },
            }
            div { class: "upcoming-radius", role: "group",
                span { {appearance.tr("Search radius")} }
                for choice in RADII {
                    button {
                        key: "{choice}",
                        "data-testid": "tcg-plus-upcoming-km-{choice}",
                        "aria-pressed": if choice == km { "true" } else { "false" },
                        onclick: {
                            let port_km = Rc::clone(&port_km);
                            move |_| {
                                port_km.choose_upcoming_km(choice);
                                reload.with_mut(|n| *n += 1);
                            }
                        },
                        {appearance.with_tr(|tr| fill(&tr("{km} km"), &[("km", &choice.to_string())]))}
                    }
                }
            }
        }
    }
}

/// The events found, or the line that none were within the radius of the store; `current` while they are TCG+'s answer
/// to the last ask.
#[component]
fn Rows(view: UpcomingView, reload: Signal<u64>, current: bool) -> Element {
    let appearance = use_appearance();
    let lang = *appearance.lang.read();
    if view.rows.is_empty() {
        let store = view.chosen.clone().unwrap_or_default();
        let km = view.km.to_string();
        let line = appearance.with_tr(|tr| {
            fill(
                &tr("No events in the next 4 weeks within {km} km of {store}."),
                &[("km", &km), ("store", &store)],
            )
        });
        return rsx! {
            p { class: "text", "data-testid": "tcg-plus-upcoming-none", "{line}" }
        };
    }
    rsx! {
        ul { class: "tcg-events", "data-testid": "tcg-plus-upcoming-events",
            for row in view.rows {
                UpcomingItem { key: "{row.tcg_id}", row: row.clone(), lang, reload, current }
            }
        }
    }
}

/// One event: when, its name and store, the fee, the places and the state chip.
#[component]
fn UpcomingItem(row: UpcomingRow, lang: Lang, reload: Signal<u64>, current: bool) -> Element {
    let appearance = use_appearance();
    let fee = row.price.as_ref().map(|price| fee_text(price, lang));
    let places = row
        .capacity
        .map(|n| appearance.with_tr(|tr| fill(&tr("{n} places"), &[("n", &n.to_string())])));
    let chip = match &row.state {
        UpcomingState::Entered => appearance.tr("Entered"),
        UpcomingState::Full => appearance.tr("Full"),
        UpcomingState::Lottery => appearance.tr("Lottery"),
        UpcomingState::Open => appearance.tr("Open now"),
        UpcomingState::Opens(when) => appearance.with_tr(|tr| fill(&tr("Entry opens {time}"), &[("time", when)])),
    };
    rsx! {
        li { class: "tcg-event", "data-testid": "tcg-plus-upcoming-row",
            span { class: "tcg-event-when", "{when_of(&row.starts)}" }
            span { class: "tcg-event-title", "{row.title}" }
            // an event with no name of its own is called by its store: said once
            if row.store != row.title {
                span { class: "tcg-event-store", "{row.store}" }
            }
            if let Some(fee) = fee {
                span { class: "tcg-event-fee", "{fee}" }
            }
            if let Some(places) = places {
                span { class: "tcg-event-places", "{places}" }
            }
            span { class: "tcg-event-state", "{chip}" }
            div { class: "tcg-event-actions",
                RowActions { row: row.clone(), reload, current }
            }
        }
    }
}

/// The row's entry actions: **Enter** (open the questions) while entry is open or by lottery, and **Withdraw** on an
/// entered row. Each opens its panel inline; one that failed can be sent again once the list is `current`, so the row
/// says whether TCG+ took it.
#[component]
fn RowActions(row: UpcomingRow, reload: Signal<u64>, current: bool) -> Element {
    let appearance = use_appearance();
    let mut entering = use_signal(|| false);
    let mut withdrawal: Signal<Withdrawal> = use_signal(|| None);
    // a withdrawal closes the entry's panel, whatever came of it: its "You're in." may no longer be so
    use_effect(move || {
        if withdrawal.read().is_some() {
            entering.set(false);
        }
    });
    let can_enter = matches!(row.state, UpcomingState::Open | UpcomingState::Lottery);
    let entered = matches!(row.state, UpcomingState::Entered);
    rsx! {
        if can_enter && !entering() {
            button { class: "tonal-button", "data-testid": "tcg-plus-enter-open", onclick: move |_| {
                withdrawal.set(None);
                entering.set(true);
            },
                {appearance.tr("Enter")}
            }
        }
        if entering() {
            EntryPanel { tcg_id: row.tcg_id, title: row.title.clone(), reload, again: current && can_enter }
        }
        if entered || withdrawal.read().is_some() {
            WithdrawPanel { tcg_id: row.tcg_id, title: row.title.clone(), outcome: withdrawal, reload, again: current && entered }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Load, Price, after_read, fee_text, when_of};
    use crate::upcoming::UpcomingView;
    use timtapper_i18n::Lang;
    use timtapper_tcg_import::ImportReason;

    /// Regression: with the connection down, the list read again after an entry failed too and took the entry's
    /// "check the list before you try again" away with it.
    #[test]
    fn a_list_that_cannot_be_read_again_stays_with_the_reason() {
        let view = UpcomingView::default();
        let kept = after_read(&Load::Ready(view.clone(), None), Err(ImportReason::Network));
        assert!(kept == Load::Ready(view.clone(), Some(ImportReason::Network)));
        assert!(
            after_read(&kept, Ok(view.clone())) == Load::Ready(view, None),
            "read again: no reason left"
        );
        assert!(after_read(&Load::Loading, Err(ImportReason::Network)) == Load::Failed(ImportReason::Network));
    }

    #[test]
    fn fees_read_in_the_locale() {
        let seven = Price {
            minor: 700,
            currency: "EUR".into(),
        };
        assert_eq!(fee_text(&seven, Lang::En), "€7.00");
        assert_eq!(fee_text(&seven, Lang::Es), "7,00 €");
        assert_eq!(fee_text(&seven, Lang::Gl), "7,00 €");
        let other = Price {
            minor: 1205,
            currency: "USD".into(),
        };
        assert_eq!(fee_text(&other, Lang::En), "12.05 USD");
    }

    #[test]
    fn a_start_reads_to_the_minute() {
        assert_eq!(when_of("2026-12-28T10:30:00"), "2026-12-28 10:30");
    }
}
