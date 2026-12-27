/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 01:46:20.520828
+ Revised: 	2026/12/27 06:08:11.390789
*/

//! What must go on when the person leaves the app: an import, or following a running event. The app keeps itself running
//! for as long (on Android with a notification, `packaging/android/KeepRunning.kt`), and rests otherwise. This file says
//! what is going on and how the notification words it; the app does the keeping (`TcgPlusPort::keep_running`).

use dioxus::prelude::*;
use timtapper_i18n::Translate;
use timtapper_ui_shared::use_appearance;

use crate::hold::Hold;
use crate::labels::progress_line;
use crate::port::{RunPhase, RunView, port};
use crate::retry::{held, offline, use_retry};

/// The words of the notification shown while the app works out of sight.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkNote {
    /// The notification channel's name.
    pub channel: String,
    /// What is going on.
    pub text: String,
    /// What to say when the system pauses the work.
    pub paused: String,
}

/// Tells the app to keep running while there is work, and to rest when it is over. Call it once, at the root.
///
/// `hold` says whether a followed event needs it.
pub fn use_keep_running(hold: Signal<Hold>) {
    let port = port();
    let tries = use_retry();
    let appearance = use_appearance();
    let note = use_memo({
        let port = port.clone();
        move || {
            let port = port.as_ref()?;
            let (run, importing) = (port.run_view(), port.importing());
            let work = work(&run.read(), *importing.read(), tries())
                .or_else(|| (hold() == Hold::Keep).then_some(Work::Following))?;
            Some(appearance.with_tr(|tr| work_note(work, &run.read(), tr)))
        }
    });
    // the first run with nothing going on asks for nothing: only a change is told
    let mut told = use_signal(|| None::<WorkNote>);
    use_effect(move || {
        let now = note();
        if let Some(port) = &port
            && *told.peek() != now
        {
            port.keep_running(now.as_ref());
            told.set(now);
        }
    });
}

/// What keeps the app running.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Work {
    /// An Import all: its progress line says how far.
    Run,
    /// One event is being imported.
    Import,
    /// An Import all waits for the connection to come back.
    Offline,
    /// An event is followed live.
    Following,
}

/// The import that is going on, when one is: an Import all (`run`) or that of one event; `tries` counts the tries in a row to get the connection back.
fn work(run: &RunView, importing: Option<i64>, tries: u32) -> Option<Work> {
    if matches!(run.phase, RunPhase::Running | RunPhase::Reading(_)) {
        Some(Work::Run)
    } else if importing.is_some() {
        Some(Work::Import)
    } else if offline(run) && held(tries) {
        Some(Work::Offline)
    } else {
        None
    }
}

/// The words for `work`.
fn work_note(work: Work, run: &RunView, tr: Translate<'_>) -> WorkNote {
    WorkNote {
        channel: tr("Work in progress"),
        text: match work {
            Work::Run => progress_line(run, tr),
            Work::Import => tr("Importing…"),
            Work::Offline => tr("No connection: the import goes on when it's back"),
            Work::Following => tr("Following your event live"),
        },
        paused: tr("Paused by Android. Open Timtapper to carry on."),
    }
}

#[cfg(test)]
mod tests {
    use super::{Work, work, work_note};
    use crate::port::{RunPhase, RunView};
    use timtapper_tcg_import::ImportReason;

    fn run(phase: RunPhase) -> RunView {
        RunView {
            phase,
            total: 12,
            done: 3,
            ..RunView::idle()
        }
    }

    #[test]
    fn an_import_keeps_the_app_running_and_says_how_far_it_is() {
        let going = run(RunPhase::Running);
        assert_eq!(work(&going, None, 0), Some(Work::Run));
        assert_eq!(
            work_note(Work::Run, &going, &|text: &str| text.to_owned()).text,
            "3 of 12"
        );
        assert_eq!(work(&run(RunPhase::Reading(1)), None, 0), Some(Work::Run));
        assert_eq!(work(&RunView::idle(), Some(7), 0), Some(Work::Import));
    }

    #[test]
    fn a_lost_connection_holds_the_app_for_a_while_only() {
        let lost = run(RunPhase::Stopped(ImportReason::Network));
        assert_eq!(work(&lost, None, 0), Some(Work::Offline));
        assert_eq!(work(&lost, None, 100), None);
    }

    #[test]
    fn a_run_that_ended_lets_the_app_rest() {
        for phase in [
            RunPhase::Idle,
            RunPhase::Finished,
            RunPhase::Cancelled,
            RunPhase::Stopped(ImportReason::Blocked),
        ] {
            assert_eq!(work(&run(phase), None, 0), None, "{phase:?}");
        }
    }
}
