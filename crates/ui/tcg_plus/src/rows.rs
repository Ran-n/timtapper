/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:02:20.533016
+ Revised: 	2026/12/23 15:00:26.420805
*/

//! One TCG+ event on the "From TCG+" list: its date, name, store and state, and the actions that apply to it (Import,
//! Open, Refresh). An import runs in the background and its row shows it until the answer: "Importing…", or "Waiting for
//! the current event…" while an import-all run finishes its event, then "Imported" with Open, in place, with the list
//! kept on screen. A refusal is shown on the row in words.

use std::{collections::BTreeMap, rc::Rc};

use dioxus::{core::spawn_forever, prelude::*};
use timtapper_tcg_import::ImportReason;
use timtapper_ui_shared::{Appearance, Notifier, Services, use_appearance, use_services};

use crate::merge::{MergeAsk, UndoMerge};
use crate::port::{ImportAnswer, MergeQuestion, RunPhase, TcgPlusPort, TcgRow, port};
use crate::screen::Load;

/// Where one row's import is, while it has no answer yet or has been refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowState {
    /// Asked for; the owner has it (its label says whether it has started).
    Pending,
    /// Refused, for this reason.
    Failed(ImportReason),
    /// The person is asked whether a hand-made event is this one.
    Asking(MergeQuestion),
    /// Merged into the hand-made event with this id: Undo is offered until the screen is left.
    Merged(i64),
}

/// What the rows share: the listing's rows (an import updates its row in place), the rows' import states, where a
/// refusal of a refresh is posted, and the language on screen.
#[derive(Clone, Copy, PartialEq)]
pub struct Ui {
    /// The listing as the screen holds it.
    pub load: Signal<Load>,
    /// The import state of each row, by TCG+ id (a row without one is idle).
    pub states: Signal<BTreeMap<i64, RowState>>,
    /// Where a refusal is posted.
    pub notifier: Notifier,
    /// The theme's language (the labels and the notices' words).
    pub appearance: Appearance,
    /// Whether a page of older events is being read.
    pub older: Signal<bool>,
}

/// One TCG+ event row. `on_open` opens the stored event by its id.
#[component]
pub fn EventRow(row: TcgRow, ui: Ui, on_open: Callback<i64>) -> Element {
    let Some(port) = port() else {
        return rsx! {};
    };
    let appearance = use_appearance();
    // read here, so the row is drawn again when the single import or the run changes
    let importing = *port.importing().read();
    let running = port.run_view().read().phase == RunPhase::Running;
    let state = match (row.stored, ui.states.read().get(&row.tcg_id).cloned()) {
        (Some(_), _) | (None, Some(RowState::Merged(_))) => appearance.tr("Imported"),
        // waiting while an import-all run finishes its event, when this row is not the one being imported
        (None, Some(RowState::Pending)) if running && importing != Some(row.tcg_id) => {
            appearance.tr("Waiting for the current event…")
        }
        (None, Some(RowState::Pending)) => appearance.tr("Importing…"),
        (None, Some(RowState::Asking(_))) => appearance.tr("Waiting for your answer"),
        (None, Some(RowState::Failed(reason))) => appearance.with_tr(|tr| reason.label(tr)),
        (None, None) => appearance.tr("Not imported"),
    };
    let tcg_id = row.tcg_id;
    let date = row.date.clone().unwrap_or_default();
    let store = row.store.clone().unwrap_or_default();
    rsx! {
        li { class: "tcg-event", "data-testid": "tcg-plus-row",
            span { class: "date", "{date}" }
            span { class: "title", "{row.title}" }
            // an event with no name of its own is called by its store: said once
            if !store.is_empty() && store != row.title {
                span { class: "store", "{store}" }
            }
            if row.today {
                span { class: "tag", {appearance.tr("Today")} }
            }
            span { class: "state", "data-testid": "tcg-plus-state", "{state}" }
            if let Some(RowState::Asking(question)) = ui.states.read().get(&tcg_id).cloned() {
                MergeAsk { question, ui }
            }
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
    let services = use_services();
    let pending = ui.states.read().get(&row.tcg_id) == Some(&RowState::Pending);
    // the merge question carries its own answers
    let asking = matches!(ui.states.read().get(&row.tcg_id), Some(RowState::Asking(_)));
    let import = import_action(Rc::clone(&port), row.tcg_id, ui, services.clone());
    let refresh = refresh_action(port, row.stored, ui, services);
    let stored = row.stored;
    rsx! {
        div { class: "buttons",
            match stored {
                Some(id) => rsx! {
                    button { class: "tonal-button", "data-testid": "tcg-plus-open", onclick: move |_| on_open.call(id),
                        {appearance.tr("Open")}
                    }
                },
                None if asking => rsx! {},
                None => rsx! {
                    button { class: if pending { "tonal-button at-limit" } else { "tonal-button" },
                        "data-testid": "tcg-plus-import", "aria-disabled": "{pending}", onclick: import,
                        {appearance.tr("Import")}
                    }
                },
            }
            if matches!(ui.states.read().get(&row.tcg_id), Some(RowState::Merged(_))) {
                UndoMerge { tcg_id: row.tcg_id, ui }
            }
            if row.today && stored.is_some() {
                button { class: "tonal-button", "data-testid": "tcg-plus-refresh", onclick: refresh,
                    {appearance.tr("Refresh")}
                }
            }
        }
    }
}

/// "Import" for one event: the row is pending until the owner answers; the answer is then shown on the row.
fn import_action(port: Rc<dyn TcgPlusPort>, tcg_id: i64, ui: Ui, services: Services) -> impl FnMut(Event<MouseData>) {
    move |_| {
        let port = Rc::clone(&port);
        let services = services.clone();
        let mut states = ui.states;
        if states.read().get(&tcg_id) == Some(&RowState::Pending) {
            return;
        }
        states.write().insert(tcg_id, RowState::Pending);
        // spawn_forever: the answer must land (and the Events tab refresh) even when this screen has been left
        spawn_forever(async move {
            let answer = port.import_one(tcg_id).await;
            settle_import(answer, tcg_id, ui, &services);
        });
    }
}

/// Shows an import's answer on its row: a stored event turns to "Imported" with Open, in place (the list is not read
/// again), with a notice and the Events tab refreshed; a refusal stays on the row in words.
fn settle_import(answer: Result<ImportAnswer, ImportReason>, tcg_id: i64, ui: Ui, services: &Services) {
    let mut states = ui.states;
    match answer {
        Ok(ImportAnswer::Ask(question)) => {
            if let Ok(mut states) = states.try_write() {
                states.insert(tcg_id, RowState::Asking(question));
            }
        }
        Ok(ImportAnswer::Stored(event_id)) => {
            if let Ok(mut states) = states.try_write() {
                states.remove(&tcg_id);
            }
            if let Some(title) = mark_stored(ui.load, tcg_id, event_id) {
                ui.notifier.info(format!("{}: {title}", ui.appearance.tr("Imported")));
            }
            services.refresh();
        }
        Err(reason) => {
            tracing::warn!(?reason, "TCG+ event not imported");
            if let Ok(mut states) = states.try_write() {
                states.insert(tcg_id, RowState::Failed(reason));
            }
        }
    }
}

/// Marks the row `tcg_id` stored as `event_id` in the listing the screen holds, and returns its title (none when the
/// screen has been left or the row is no longer listed).
pub(crate) fn mark_stored(mut load: Signal<Load>, tcg_id: i64, event_id: i64) -> Option<String> {
    let mut current = load.try_write().ok()?;
    let rows = &mut current.view_mut()?.rows;
    let row = rows.iter_mut().find(|row| row.tcg_id == tcg_id)?;
    row.stored = Some(event_id);
    Some(row.title.clone())
}

/// Marks the row `tcg_id` not stored again (after an undo): it is listed as it was before the merge.
pub(crate) fn clear_stored(mut load: Signal<Load>, tcg_id: i64) {
    let Ok(mut current) = load.try_write() else {
        return;
    };
    let Some(view) = current.view_mut() else {
        return;
    };
    if let Some(row) = view.rows.iter_mut().find(|row| row.tcg_id == tcg_id) {
        row.stored = None;
    }
}

/// "Refresh" for a stored event: the port refreshes it, and the Events tab is refreshed when it lands.
fn refresh_action(
    port: Rc<dyn TcgPlusPort>,
    stored: Option<i64>,
    ui: Ui,
    services: Services,
) -> impl FnMut(Event<MouseData>) {
    move |_| {
        let Some(event_id) = stored else {
            return;
        };
        let port = Rc::clone(&port);
        let services = services.clone();
        spawn_forever(async move {
            match port.refresh(event_id).await {
                Ok(()) => services.refresh(),
                Err(reason) => {
                    tracing::warn!(?reason, "TCG+ event not refreshed");
                    ui.notifier.error(ui.appearance.with_tr(|tr| reason.label(tr)));
                }
            }
        });
    }
}
