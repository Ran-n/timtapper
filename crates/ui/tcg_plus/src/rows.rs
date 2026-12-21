/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:02:20.533016
+ Revised: 	2026/12/21 18:53:01.977527
*/

//! One TCG+ event on the "From TCG+" list: its date, name, store and state, and the actions that apply to it (Import,
//! Open, Refresh). Each action runs in the background and reports a refusal in words.

use std::rc::Rc;

use dioxus::prelude::*;
use timtapper_tcg_import::ImportReason;
use timtapper_ui_shared::{Appearance, Notifier, use_appearance};

use crate::port::{RunPhase, TcgPlusPort, TcgRow, port};

/// What the rows share: the list's reload signal, where a refusal is posted, and the language on screen.
#[derive(Clone, Copy, PartialEq)]
pub struct Ui {
    /// Bumped when the listing must be read again.
    pub reload: Signal<u64>,
    /// Where a refusal is posted.
    pub notifier: Notifier,
    /// The theme's language (the refusal's words).
    pub appearance: Appearance,
}

/// One TCG+ event row. `on_open` opens the stored event by its id.
#[component]
pub fn EventRow(row: TcgRow, ui: Ui, on_open: Callback<i64>) -> Element {
    let appearance = use_appearance();
    let state = if row.stored.is_some() {
        appearance.tr("Imported")
    } else {
        appearance.tr("Not imported")
    };
    let date = row.date.clone().unwrap_or_default();
    let store = row.store.clone().unwrap_or_default();
    rsx! {
        li { class: "tcg-event", "data-testid": "tcg-plus-row",
            span { class: "date", "{date}" }
            span { class: "title", "{row.title}" }
            if !store.is_empty() {
                span { class: "store", "{store}" }
            }
            if row.today {
                span { class: "tag", {appearance.tr("Today")} }
            }
            span { class: "state", "data-testid": "tcg-plus-state", "{state}" }
            RowActions { row, ui, on_open }
        }
    }
}

/// The buttons of one row: Open or Import, and Refresh for a running stored event.
#[component]
fn RowActions(row: TcgRow, ui: Ui, on_open: Callback<i64>) -> Element {
    let Some(port) = port() else {
        return rsx! {};
    };
    let appearance = use_appearance();
    let busy = port.run_view().read().phase == RunPhase::Running;
    let import = import_action(Rc::clone(&port), row.tcg_id, ui);
    let refresh = refresh_action(port, row.stored, ui);
    let stored = row.stored;
    rsx! {
        div { class: "buttons",
            match stored {
                Some(id) => rsx! {
                    button { class: "tonal-button", "data-testid": "tcg-plus-open", onclick: move |_| on_open.call(id),
                        {appearance.tr("Open")}
                    }
                },
                None => rsx! {
                    button { class: if busy { "tonal-button at-limit" } else { "tonal-button" },
                        "data-testid": "tcg-plus-import", "aria-disabled": "{busy}", onclick: import,
                        {appearance.tr("Import")}
                    }
                },
            }
            if row.today && stored.is_some() {
                button { class: "tonal-button", "data-testid": "tcg-plus-refresh", onclick: refresh,
                    {appearance.tr("Refresh")}
                }
            }
        }
    }
}

/// "Import" for one event: the port imports it in the background, then the listing is read again.
fn import_action(port: Rc<dyn TcgPlusPort>, tcg_id: i64, ui: Ui) -> impl FnMut(Event<MouseData>) {
    move |_| {
        let port = Rc::clone(&port);
        // scoped to the row: the port's owner runs the import on its own task, so leaving the row only drops the reply
        spawn(async move {
            let answer = port.import_one(tcg_id).await.map(|_| ());
            report_then_reload(answer, ui);
        });
    }
}

/// "Refresh" for a stored event: the port refreshes it, then the listing is read again.
fn refresh_action(port: Rc<dyn TcgPlusPort>, stored: Option<i64>, ui: Ui) -> impl FnMut(Event<MouseData>) {
    move |_| {
        let Some(event_id) = stored else {
            return;
        };
        let port = Rc::clone(&port);
        spawn(async move {
            let answer = port.refresh(event_id).await;
            report_then_reload(answer, ui);
        });
    }
}

/// Reads the answer: a refusal is posted in words, a success reads the listing again.
fn report_then_reload(answer: Result<(), ImportReason>, ui: Ui) {
    let mut reload = ui.reload;
    match answer {
        Ok(()) => *reload.write() += 1,
        Err(reason) => {
            tracing::warn!(?reason, "TCG+ event not imported");
            ui.notifier.error(ui.appearance.with_tr(|tr| reason.label(tr)));
        }
    }
}
