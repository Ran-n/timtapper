/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:02:20.722788
+ Revised: 	2026/12/23 03:55:02.838712
*/

//! Events › "From TCG+": the player's TCG+ events, as the listing gives them, each imported or not; "Import all" as a
//! background run with its progress, Cancel, and Resume after a stop. Opening an imported event goes to its screen.
//! The run's progress lives in the port, so it survives leaving this screen. The list is never blanked while it is read
//! again: its rows stay on screen under "Updating…".

use std::collections::BTreeMap;
use std::rc::Rc;

use dioxus::prelude::*;
use timtapper_i18n::fill;
use timtapper_tcg_import::ImportReason;
use timtapper_ui_shared::{BackBar, use_appearance, use_notifier, use_services};

use crate::labels::progress_line;
use crate::older::OlderRow;
use crate::port::{ListingView, RunPhase, RunView, TcgPlusPort, TcgRow, port};
use crate::rows::{EventRow, RowState, Ui};
use crate::tabs::{TabBar, UPCOMING};
use crate::upcoming_tab::UpcomingTab;

/// The listing as the screen holds it.
#[derive(Clone, PartialEq)]
pub enum Load {
    /// Being read from TCG+ for the first time (nothing kept to show yet).
    Loading,
    /// The kept list on screen while the first page is read again.
    Refreshing(ListingView),
    /// Read: the kept list as it now stands (empty when the player has no events).
    Ready(ListingView),
    /// The refresh was refused: the kept list stays on screen, and the reason says why.
    Kept(ListingView, ImportReason),
    /// TCG+ refused or couldn't answer, and nothing is kept.
    Failed(ImportReason),
}

impl Load {
    /// The list on screen now, when there is one (a read that's under way keeps it).
    pub fn view(&self) -> Option<&ListingView> {
        match self {
            Self::Refreshing(view) | Self::Ready(view) | Self::Kept(view, _) => Some(view),
            Self::Loading | Self::Failed(_) => None,
        }
    }

    /// The same, for a change to the rows (an import marks its row stored).
    pub fn view_mut(&mut self) -> Option<&mut ListingView> {
        match self {
            Self::Refreshing(view) | Self::Ready(view) | Self::Kept(view, _) => Some(view),
            Self::Loading | Self::Failed(_) => None,
        }
    }
}

/// What the screen shows once the refresh answered: the new list, or, when it was refused, the kept one (when there is
/// one) with the reason, so the list stays on screen.
fn refreshed(answer: Result<ListingView, ImportReason>, kept: Option<ListingView>) -> Load {
    match (answer, kept) {
        (Ok(view), _) => Load::Ready(view),
        (Err(reason), kept) => {
            tracing::warn!(?reason, "TCG+ listing not refreshed");
            match kept {
                Some(view) => Load::Kept(view, reason),
                None => Load::Failed(reason),
            }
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
        older: use_signal(|| false),
    };
    let tab = use_signal(|| port.saved_tab());
    let upcoming_open = tab.read().as_str() == UPCOMING;
    rsx! {
        // the same top bar as the other screens opened from a tab: the way back and the title, staying on top
        div { class: "top-area tcg-plus-top",
            BackBar { title: appearance.tr("From TCG+"), on_back, children: account_line(port.as_ref()) }
        }
        main { class: "screen tcg-plus", "data-testid": "tcg-plus-screen",
            if port.signed_in() {
                TabBar { tab }
                if upcoming_open {
                    UpcomingTab {}
                } else {
                    RunBar {}
                    Events { ui, on_open }
                }
            } else {
                p { class: "text", "data-testid": "tcg-plus-signed-out",
                    {appearance.tr("Sign in to Bandai TCG+ in Settings to see your events.")}
                }
            }
        }
    }
}

/// The kept list, shown at once, then the first page of each tab read behind it. An effect, not `use_future`: that one
/// doesn't follow the signals its closure reads, so a reload never reached it. A failed refresh keeps the list.
fn use_listing(port: Rc<dyn TcgPlusPort>, reload: Signal<u64>) -> Signal<Load> {
    let mut load = use_signal(|| Load::Loading);
    use_effect(move || {
        let _ = reload();
        let port = Rc::clone(&port);
        spawn(async move {
            if !port.signed_in() {
                return;
            }
            let kept = port.listing().await;
            let kept = match kept {
                Ok(kept) => kept,
                Err(reason) => {
                    tracing::warn!(?reason, "TCG+ kept list not read");
                    return load.set(Load::Failed(reason));
                }
            };
            let kept = (!kept.rows.is_empty()).then_some(kept);
            load.set(match &kept {
                Some(view) => Load::Refreshing(view.clone()),
                None => Load::Loading,
            });
            load.set(refreshed(port.refresh_listing().await, kept));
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
        Load::Refreshing(view) => rsx! {
            p { class: "text", role: "status", "data-testid": "tcg-plus-updating", {appearance.tr("Updating…")} }
            Listed { view, ui, on_open }
        },
        Load::Ready(view) if view.rows.is_empty() => rsx! {
            p { class: "text", "data-testid": "tcg-plus-empty", {appearance.tr("You have no events on TCG+ yet.")} }
        },
        Load::Ready(view) => rsx! {
            Listed { view, ui, on_open }
        },
        Load::Kept(view, reason) => {
            let why = appearance.with_tr(|tr| reason.label(tr));
            rsx! {
                p { class: "text error", role: "alert", "data-testid": "tcg-plus-error",
                    {appearance.tr("Could not read your events from TCG+.")} " " "{why}"
                }
                Listed { view, ui, on_open }
            }
        }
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
    }
}

/// The kept list's rows, the time it was read, and the line that loads older events (or says that's all).
#[component]
fn Listed(view: ListingView, ui: Ui, on_open: Callback<i64>) -> Element {
    let Some(port) = port() else {
        return rsx! {};
    };
    let appearance = use_appearance();
    let expired = *port.expired().read();
    let updated = view
        .updated
        .clone()
        .map(|at| appearance.with_tr(|tr| fill(&tr("Updated {time}"), &[("time", &at)])));
    let (more, rows) = (view.more, view.rows);
    let (checking, others): (Vec<TcgRow>, Vec<TcgRow>) = rows.into_iter().partition(|row| row.check);
    rsx! {
        if expired {
            p { class: "text error", role: "alert",
                {appearance.tr("Your TCG+ sign-in has expired. Sign in again to keep importing.")}
            }
        }
        if let Some(line) = updated {
            p { class: "text", "data-testid": "tcg-plus-updated", "{line}" }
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
        OlderRow { ui, more }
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
