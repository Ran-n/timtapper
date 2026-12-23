/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:02:20.722788
+ Revised: 	2026/12/23 02:35:10.935356
*/

//! Events › "From TCG+": the player's TCG+ events, as the listing gives them, each imported or not; "Import all" as a
//! background run with its progress, Cancel, and Resume after a stop. Opening an imported event goes to its screen.
//! The run's progress lives in the port, so it survives leaving this screen. The list is never blanked while it is read
//! again: its rows stay on screen under "Updating…".

use std::collections::BTreeMap;
use std::rc::Rc;

use dioxus::prelude::*;
use timtapper_tcg_import::ImportReason;
use timtapper_ui_shared::{BackBar, use_appearance, use_notifier, use_services};

use crate::labels::progress_line;
use crate::port::{RunPhase, RunView, TcgPlusPort, TcgRow, port};
use crate::rows::{EventRow, RowState, Ui};

/// The listing as the screen holds it.
#[derive(Clone, PartialEq)]
pub enum Load {
    /// Being read from TCG+ for the first time (nothing to show yet).
    Loading,
    /// Read again: the rows read last time stay on screen until the new ones come.
    Refreshing(Vec<TcgRow>),
    /// Read: the events (none when the player has none).
    Ready(Vec<TcgRow>),
    /// TCG+ refused or couldn't answer.
    Failed(ImportReason),
}

impl Load {
    /// The rows on screen now, when there are some (a read that's under way keeps them).
    fn rows(&self) -> Option<Vec<TcgRow>> {
        match self {
            Self::Refreshing(rows) | Self::Ready(rows) => Some(rows.clone()),
            Self::Loading | Self::Failed(_) => None,
        }
    }
}

/// The "From TCG+" screen. `on_back` leaves it; `on_open` opens a stored event by its id.
#[component]
pub fn TcgPlusScreen(on_back: Callback<()>, on_open: Callback<i64>) -> Element {
    let Some(port) = port() else {
        return rsx! {};
    };
    let appearance = use_appearance();
    let view = port.run_view();
    let reload = use_signal(|| 0_u64);
    let load = use_listing(Rc::clone(&port), reload);
    use_finished_run(view, reload);
    let ui = Ui {
        load,
        states: use_signal(BTreeMap::<i64, RowState>::new),
        notifier: use_notifier(),
        appearance,
    };
    rsx! {
        // the same top bar as the other screens opened from a tab: the way back and the title, staying on top
        div { class: "top-area tcg-plus-top",
            BackBar { title: appearance.tr("From TCG+"), on_back, children: account_line(port.as_ref()) }
        }
        main { class: "screen tcg-plus", "data-testid": "tcg-plus-screen",
            if port.signed_in() {
                RunBar {}
                Events { ui, on_open }
            } else {
                p { class: "text", "data-testid": "tcg-plus-signed-out",
                    {appearance.tr("Sign in to Bandai TCG+ in Settings to see your events.")}
                }
            }
        }
    }
}

/// The listing, read when the screen opens and again whenever `reload` changes. An effect, not `use_future`: that
/// one doesn't follow the signals its closure reads, so a reload never reached it. A reload keeps the rows on screen.
fn use_listing(port: Rc<dyn TcgPlusPort>, reload: Signal<u64>) -> Signal<Load> {
    let mut load = use_signal(|| Load::Loading);
    use_effect(move || {
        let _ = reload();
        let port = Rc::clone(&port);
        spawn(async move {
            if !port.signed_in() {
                return;
            }
            let kept = load.peek().rows();
            load.set(match kept {
                Some(rows) => Load::Refreshing(rows),
                None => Load::Loading,
            });
            let answer = port.listing().await;
            load.set(match answer {
                Ok(rows) => Load::Ready(rows),
                Err(reason) => {
                    tracing::warn!(?reason, "TCG+ listing not read");
                    Load::Failed(reason)
                }
            });
        });
    });
    load
}

/// When a run stops or finishes, the events list is redrawn (its imports are stored) and the listing is read again.
fn use_finished_run(view: Signal<RunView>, reload: Signal<u64>) {
    let services = use_services();
    use_effect(move || {
        let phase = view.read().phase;
        if matches!(phase, RunPhase::Finished | RunPhase::Stopped(_) | RunPhase::Cancelled) {
            services.refresh();
            let mut reload = reload;
            *reload.write() += 1;
        }
    });
}

/// The run's controls and its progress line: Import all, Cancel while running, Resume after a stop.
#[component]
fn RunBar() -> Element {
    let Some(port) = port() else {
        return rsx! {};
    };
    let appearance = use_appearance();
    let current = port.run_view().read().clone();
    let running = current.phase == RunPhase::Running;
    let resumable = matches!(current.phase, RunPhase::Stopped(_) | RunPhase::Cancelled);
    let line = appearance.with_tr(|tr| progress_line(&current, tr));
    let (start, cancel, resume) = (Rc::clone(&port), Rc::clone(&port), Rc::clone(&port));
    rsx! {
        div { class: "tcg-run", "data-testid": "tcg-plus-run",
            if !line.is_empty() {
                p { class: "text", role: "status", "data-testid": "tcg-plus-progress", "{line}" }
            }
            div { class: "buttons",
                if running {
                    button { class: "tonal-button", "data-testid": "tcg-plus-cancel",
                        onclick: move |_| cancel.cancel(), {appearance.tr("Cancel")}
                    }
                } else if resumable {
                    button { class: "tonal-button", "data-testid": "tcg-plus-resume",
                        onclick: move |_| resume.resume(), {appearance.tr("Resume")}
                    }
                } else {
                    button { class: "tonal-button", "data-testid": "tcg-plus-import-all",
                        onclick: move |_| start.start_run(), {appearance.tr("Import all")}
                    }
                }
            }
        }
    }
}

/// The listing's states: loading, a refusal (in words), none, or the events (kept on screen while read again).
#[component]
fn Events(ui: Ui, on_open: Callback<i64>) -> Element {
    let appearance = ui.appearance;
    let current = ui.load.read().clone();
    match current {
        Load::Loading => rsx! {
            p { class: "text", role: "status", "data-testid": "tcg-plus-loading", {appearance.tr("Loading your events…")} }
        },
        Load::Refreshing(rows) => rsx! {
            p { class: "text", role: "status", "data-testid": "tcg-plus-updating", {appearance.tr("Updating…")} }
            EventList { rows, ui, on_open }
        },
        Load::Failed(ImportReason::SignedOut) => rsx! {
            p { class: "text error", role: "alert", "data-testid": "tcg-plus-expired",
                {appearance.tr("Your TCG+ sign-in has expired. Sign in again to keep importing.")}
            }
        },
        Load::Failed(reason) if stopped_for(reason) => rsx! {
            // the run's bar above shows the reason; the listing, refused for the same reason, points at it
            p { class: "text", "data-testid": "tcg-plus-see-above",
                {appearance.tr("See above:")} " " {appearance.with_tr(|tr| reason.label(tr))}
            }
        },
        Load::Failed(reason) => {
            let why = appearance.with_tr(|tr| reason.label(tr));
            rsx! {
                p { class: "text error", role: "alert", "data-testid": "tcg-plus-error",
                    {appearance.tr("Could not read your events from TCG+.")} " " "{why}"
                }
            }
        }
        Load::Ready(rows) if rows.is_empty() => rsx! {
            p { class: "text", "data-testid": "tcg-plus-empty", {appearance.tr("You have no events on TCG+ yet.")} }
        },
        Load::Ready(rows) => rsx! {
            EventList { rows, ui, on_open }
        },
    }
}

/// The events read: a note when the sign-in expired, then the rows.
#[component]
fn EventList(rows: Vec<TcgRow>, ui: Ui, on_open: Callback<i64>) -> Element {
    let Some(port) = port() else {
        return rsx! {};
    };
    let appearance = use_appearance();
    let expired = *port.expired().read();
    let (checking, others): (Vec<TcgRow>, Vec<TcgRow>) = rows.into_iter().partition(|row| row.check);
    rsx! {
        if expired {
            p { class: "text error", role: "alert",
                {appearance.tr("Your TCG+ sign-in has expired. Sign in again to keep importing.")}
            }
        }
        if !checking.is_empty() {
            section { class: "tcg-check", "data-testid": "tcg-plus-check",
                h2 { {appearance.tr("Check these")} }
                p { class: "caption", {appearance.tr("Import one to see whether it is an event you already added by hand.")} }
                ul { class: "tcg-events",
                    for row in checking {
                        EventRow { key: "{row.tcg_id}", row, ui, on_open }
                    }
                }
            }
        }
        ul { class: "tcg-events", "data-testid": "tcg-plus-events",
            for row in others {
                EventRow { key: "{row.tcg_id}", row, ui, on_open }
            }
        }
    }
}

/// Whether the import run stopped for `reason`, so its bar already shows it.
fn stopped_for(reason: ImportReason) -> bool {
    port().is_some_and(|port| port.run_view().peek().phase == RunPhase::Stopped(reason))
}

/// The cached player's name, under the screen's title, so the person sees which account the list belongs to.
fn account_line(port: &dyn TcgPlusPort) -> Element {
    match port.account().and_then(|account| account.name) {
        Some(name) => rsx! {
            span { class: "caption top-bar-who", "data-testid": "tcg-plus-who-bar", "{name}" }
        },
        None => rsx! {},
    }
}
