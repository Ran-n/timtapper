/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 03:07:35.428961
+ Revised: 	2026/12/27 14:04:00.357198
*/

//! What Settings and the banner can ask of the updater: check, install, cancel, skip, the automatic check, restart and
//! hiding the banner.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use dioxus::{core::spawn_forever, prelude::*};
use timtapper_ui_shared::{Schedule, UpdateActions, UpdateError, UpdateState, UpdateStatus, UpdateTask};

use super::{AUTOMATIC, Handle, SKIPPED, Why, schedule, work};

/// Stops the background work, then starts `exe`, which the app then exits for at once (the process ends after a start
/// that worked). The stop is `shutdown::run`: it raises the flag of each background task and waits up to 1.5 s for them
/// to end, so the new program never runs beside this one's work. Work still running after that is cut off, and the
/// log says so. A start that fails is returned for the person to see.
pub(super) fn stop_then_start(
    exe: &std::path::Path,
    stop: impl FnOnce(),
    start: impl FnOnce(&std::path::Path) -> Result<(), timtapper_updater::install::InstallError>,
) -> Result<(), timtapper_updater::install::InstallError> {
    stop();
    start(exe)
}

/// What the state shows after the installed program didn't start: the task stays `Installed` (the banner and Settings
/// keep the update in view), and the error names the version and why it didn't start. The program was replaced, so
/// no download page is offered; the person closes Timtapper and starts it.
pub(super) fn restart_failed(state: &mut UpdateState, reason: String) {
    if let UpdateTask::Installed { version } = &state.task {
        state.error = Some(UpdateError::Restart {
            version: version.clone(),
            reason,
        });
    }
}

/// Whether an update is downloading or being installed.
pub(super) fn downloading(task: &UpdateTask) -> bool {
    matches!(task, UpdateTask::Downloading { .. } | UpdateTask::Installing { .. })
}

impl Handle {
    /// The app keeps running after a restart that didn't happen: quitting's mark is cleared, and the schedule and the
    /// newer-data watch that quitting stopped start again.
    fn resume_after_failed_restart(&self) {
        timtapper_lifecycle::global().resume();
        self.0.watching.set(false);
        schedule::start(self);
    }
}

impl UpdateActions for Handle {
    fn check_now(&self) {
        self.check(Why::Asked);
    }

    fn install(&self) {
        // a second install would replace the first one's cancel flag, so the first could no longer be stopped
        if downloading(&self.0.state.peek().task) {
            tracing::warn!(target: "timtapper::update", "an update is already downloading: not started again");
            return;
        }
        let offers = self.0.offers.borrow().clone();
        let Some(newest) = offers.first() else {
            // a check since the button was drawn found nothing to offer: ask again, which shows what there is
            tracing::info!(target: "timtapper::update", "no update offered any more: checking again");
            self.check(Why::Asked);
            return;
        };
        let cancel = Arc::new(AtomicBool::new(false));
        *self.0.cancel.borrow_mut() = Some(Arc::clone(&cancel));
        let version = newest.release.version.to_string();
        self.set_state(|s| {
            s.error = None;
            s.task = UpdateTask::Downloading {
                version: version.clone(),
                done: 0,
                total: None,
            };
        });
        let handle = self.clone();
        // spawn_forever, not spawn: a task of Settings is dropped when Settings is left, which would leave the download
        // "Downloading" and never restart into the update
        spawn_forever(async move {
            let state = handle.0.state;
            // the version that came out is the one installed, or the last one that failed: a fallback names itself
            let (tried, outcome) = work::download_and_install(offers, cancel, state).await;
            handle.installed(outcome, tried);
        });
    }

    fn cancel(&self) {
        if let Some(cancel) = self.0.cancel.borrow().as_ref() {
            cancel.store(true, Ordering::SeqCst);
        }
    }

    fn skip(&self) {
        let UpdateStatus::Available { version, at } = self.0.state.peek().status.clone() else {
            return;
        };
        self.remember(SKIPPED, &version);
        self.0.offers.borrow_mut().clear();
        self.set_state(|s| s.status = UpdateStatus::Skipped { version, at });
        if self.0.running.get().is_some() {
            // it started before the skip and would offer the version again
            self.start_check(Why::Scheduled);
        }
    }

    fn stop_skipping(&self) {
        self.remember(SKIPPED, "");
        self.set_state(|s| s.hidden = None); // the start screen's link: a banner hidden before must show what it finds
        self.check(Why::Asked);
    }

    fn set_automatic(&self, schedule: Schedule) {
        let on = schedule == Schedule::Automatic;
        self.remember(AUTOMATIC, if on { "1" } else { "0" });
        self.set_state(|s| s.automatic = on);
        schedule::start(self);
    }

    fn restart_now(&self) {
        let Some(exe) = self.0.exe.borrow().clone() else {
            return;
        };
        match stop_then_start(&exe, crate::shutdown::run, |exe| {
            timtapper_updater::install::relaunch(exe, &[])
        }) {
            Ok(()) => {
                tracing::info!(target: "timtapper::update", "restarting into the update");
                std::process::exit(0);
            }
            Err(err) => {
                // background work has stopped; the person must start the app again to keep it running
                tracing::error!(target: "timtapper::update", %err, "the updated program didn't start");
                self.resume_after_failed_restart();
                self.set_state(|s| restart_failed(s, err.0));
            }
        }
    }

    fn hide_banner(&self) {
        let hidden = match &self.0.state.peek().status {
            UpdateStatus::Available { version, .. } => Some(version.clone()),
            _ => None,
        };
        self.set_state(|s| {
            s.hidden = hidden;
            s.error = None;
        });
    }
}
