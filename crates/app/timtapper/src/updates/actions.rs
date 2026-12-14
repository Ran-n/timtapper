/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 03:07:35.428961
+ Revised: 	2026/12/14 20:46:47.661569
*/

//! What Settings and the banner can ask of the updater: check, install, cancel, skip, the daily check, restart and
//! hiding the banner.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use dioxus::prelude::*;
use timtapper_ui_shared::{Schedule, UpdateActions, UpdateError, UpdateStatus, UpdateTask};

use super::{AUTOMATIC, Handle, SKIPPED, Why, schedule, work};

impl UpdateActions for Handle {
    fn check_now(&self) {
        self.check(Why::Asked);
    }

    fn install(&self) {
        let Some(offer) = self.0.offer.borrow().clone() else {
            // a check since the button was drawn found nothing to offer: ask again, which shows what there is
            tracing::info!(target: "timtapper::update", "no update offered any more: checking again");
            self.check(Why::Asked);
            return;
        };
        let cancel = Arc::new(AtomicBool::new(false));
        *self.0.cancel.borrow_mut() = Some(Arc::clone(&cancel));
        let version = offer.release.version.to_string();
        self.set_state(|s| {
            s.error = None;
            s.task = UpdateTask::Downloading {
                version: version.clone(),
                done: 0,
                total: None,
            };
        });
        let handle = self.clone();
        spawn(async move {
            let state = handle.0.state;
            let outcome = work::download_and_install(offer, cancel, state).await;
            handle.installed(outcome, version);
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
        *self.0.offer.borrow_mut() = None;
        self.set_state(|s| s.status = UpdateStatus::Skipped { version, at });
    }

    fn stop_skipping(&self) {
        self.remember(SKIPPED, "");
        self.check(Why::Asked);
    }

    fn set_automatic(&self, schedule: Schedule) {
        let on = schedule == Schedule::Daily;
        self.remember(AUTOMATIC, if on { "1" } else { "0" });
        self.set_state(|s| s.automatic = on);
        schedule::start(self);
    }

    fn restart_now(&self) {
        let Some(exe) = self.0.exe.borrow().clone() else {
            return;
        };
        match timtapper_updater::install::relaunch(&exe, &[]) {
            Ok(()) => {
                tracing::info!(target: "timtapper::update", "restarting into the update");
                crate::shutdown::run();
                std::process::exit(0);
            }
            Err(err) => {
                tracing::error!(target: "timtapper::update", %err, "the updated program didn't start");
                self.set_state(|s| {
                    s.error = Some(UpdateError::Replace {
                        path: exe.display().to_string(),
                        reason: err.0,
                        page: String::new(),
                    });
                });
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
