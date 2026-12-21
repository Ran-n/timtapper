/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:02:20.722788
+ Revised: 	2026/12/21 18:53:02.230022
*/

//! Events › "From TCG+": the player's TCG+ events, as the listing gives them, each imported or not; "Import all" as a
//! background run with its progress, Cancel, and Resume after a stop. Opening an imported event goes to its screen.
//! The run's progress lives in the port, so it survives leaving this screen.

use std::rc::Rc;

use dioxus::prelude::*;
use timtapper_tcg_import::ImportReason;
use timtapper_ui_shared::{BackBar, use_appearance, use_notifier, use_services};

use crate::labels::progress_line;
use crate::port::{RunPhase, RunView, TcgPlusPort, TcgRow, port};
use crate::rows::{EventRow, Ui};

/// The listing as the screen holds it.
#[derive(Clone, PartialEq)]
enum Load {
    /// Being read from TCG+.
    Loading,
    /// Read: the events (none when the player has none).
    Ready(Vec<TcgRow>),
    /// TCG+ refused or couldn't answer.
    Failed(ImportReason),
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
    rsx! {
        // the same top bar as the other screens opened from a tab: the way back and the title, staying on top
        div { class: "top-area",
            BackBar { title: appearance.tr("From TCG+"), on_back, children: rsx! {} }
        }
        main { class: "screen tcg-plus", "data-testid": "tcg-plus-screen",
            if port.signed_in() {
                RunBar {}
                Events { load, reload, on_open }
            } else {
                p { class: "text", "data-testid": "tcg-plus-signed-out",
                    {appearance.tr("Sign in to Bandai TCG+ in Settings to see your events.")}
                }
            }
        }
    }
}

/// The listing, read when the screen opens and again whenever `reload` changes. An effect, not `use_future`: that
/// one doesn't follow the signals its closure reads, so a reload never reached it.
fn use_listing(port: Rc<dyn TcgPlusPort>, reload: Signal<u64>) -> Signal<Load> {
    let mut load = use_signal(|| Load::Loading);
    use_effect(move || {
        let _ = reload();
        let port = Rc::clone(&port);
        spawn(async move {
            if !port.signed_in() {
                return;
            }
            load.set(Load::Loading);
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

/// The listing's states: loading, a refusal (in words), none, or the events.
#[component]
fn Events(load: Signal<Load>, reload: Signal<u64>, on_open: Callback<i64>) -> Element {
    let appearance = use_appearance();
    let notifier = use_notifier();
    let ui = Ui {
        reload,
        notifier,
        appearance,
    };
    match load() {
        Load::Loading => rsx! {
            p { class: "text", role: "status", "data-testid": "tcg-plus-loading", {appearance.tr("Loading your events…")} }
        },
        Load::Failed(ImportReason::SignedOut) => rsx! {
            p { class: "text error", role: "alert", "data-testid": "tcg-plus-expired",
                {appearance.tr("Your TCG+ sign-in has expired. Sign in again to keep importing.")}
            }
        },
        // the run's bar above already says why it stopped: the listing, refused for the same reason, says nothing more
        Load::Failed(reason) if stopped_for(&reason) => rsx! {},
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
    rsx! {
        if expired {
            p { class: "text error", role: "alert",
                {appearance.tr("Your TCG+ sign-in has expired. Sign in again to keep importing.")}
            }
        }
        ul { class: "tcg-events", "data-testid": "tcg-plus-events",
            for row in rows {
                EventRow { key: "{row.tcg_id}", row, ui, on_open }
            }
        }
    }
}

/// Whether the import run stopped for `reason`, so its bar already shows it.
fn stopped_for(reason: &ImportReason) -> bool {
    port().is_some_and(|port| port.run_view().peek().phase == RunPhase::Stopped(*reason))
}
