/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 02:44:24.324644
+ Revised: 	2026/12/27 14:04:06.590523
*/

//! The in-app updater as the screens see it: its state (a signal the app's updater keeps current), the actions
//! Settings and the banner can take, and every sentence they show, translated. The checking, downloading and
//! installing are the app's (`crates/app/timtapper/src/updates.rs`, over `timtapper-updater`); the web build has no
//! updater, so [`use_updates`] gives `None` there.

mod banner;
mod link;
mod text;
#[cfg(test)]
mod text_tests;

use std::rc::Rc;

use dioxus::prelude::*;

pub use banner::UpdateBanner;
pub use link::UpdateLink;
pub use text::{error_sentence, progress_text, reason_text, status_line};

/// What the last check found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateStatus {
    /// A build from source: no updates, no controls.
    SourceBuild,
    /// Google Play's copy, which Google Play updates: no checks, no controls.
    GooglePlay,
    /// No check has finished since the app started.
    NotChecked,
    /// A check is running.
    Checking,
    /// Nothing newer.
    UpToDate {
        /// When it was checked ("14:02").
        at: String,
    },
    /// A version that can be installed.
    Available {
        /// The version.
        version: String,
        /// When it was found.
        at: String,
    },
    /// A version is out, without a file for this system.
    NoBuild {
        /// The version.
        version: String,
    },
    /// A version is out, but the person skipped it.
    Skipped {
        /// The version.
        version: String,
        /// When it was found.
        at: String,
    },
    /// Every source failed.
    Failed {
        /// Each source's name and short reason.
        reasons: Vec<(String, String)>,
    },
}

/// What the updater is doing with an offer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateTask {
    /// Nothing.
    Idle,
    /// Downloading.
    Downloading {
        /// The version.
        version: String,
        /// Bytes so far.
        done: u64,
        /// The size, when the server said it.
        total: Option<u64>,
    },
    /// Downloaded and verified; it goes into place (an all-users install waits here for Windows' question). It can't be
    /// cancelled any more.
    Installing {
        /// The version.
        version: String,
    },
    /// In place; the program is restarting into it. If the restart fails, the error says so and the task stays here.
    Installed {
        /// The version.
        version: String,
    },
    /// Handed to Android's installer, which takes it from here.
    HandedOver {
        /// The version.
        version: String,
    },
}

/// Why an update didn't happen, for a sentence the person can act on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateError {
    /// The bytes didn't match the published checksum.
    Checksum {
        /// The version.
        version: String,
    },
    /// The file isn't signed with the release key.
    Signature {
        /// The version.
        version: String,
    },
    /// The program couldn't be replaced.
    Replace {
        /// Where it is.
        path: String,
        /// Why not (a short reason).
        reason: String,
        /// The release page, to download it by hand.
        page: String,
    },
    /// The update is in place, but the program couldn't be started again: close Timtapper and start it by hand.
    Restart {
        /// The version now installed.
        version: String,
        /// Why it didn't start (a short reason).
        reason: String,
    },
    /// The download failed.
    Download {
        /// The version.
        version: String,
        /// Why (a short reason).
        reason: String,
        /// The release page, to download it by hand.
        page: String,
    },
    /// A check the person asked for failed.
    Check {
        /// Each source's name and short reason.
        reasons: Vec<(String, String)>,
    },
}

/// Whether the updater checks on its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Schedule {
    /// At every start, and every hour while the app stays open.
    Automatic,
    /// Only when asked.
    Off,
}

/// Everything the screens show about updates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateState {
    /// The running version.
    pub version: String,
    /// What the last check found.
    pub status: UpdateStatus,
    /// What is being done with an offer.
    pub task: UpdateTask,
    /// The automatic check is on (remembered).
    pub automatic: bool,
    /// The version whose banner the person hid until the next start.
    pub hidden: Option<String>,
    /// Whether this copy can't open the data (a newer version saved it, most often), so no version may be skipped.
    pub newer_data: bool,
    /// The latest failure to show (cleared by the next action).
    pub error: Option<UpdateError>,
}

/// What the screens can ask of the updater.
pub trait UpdateActions {
    /// Checks now, showing a failure.
    fn check_now(&self);
    /// Downloads, verifies and installs the offer, then restarts into it (see [`UpdateTask::Installed`]).
    fn install(&self);
    /// Stops a download; nothing is left behind.
    fn cancel(&self);
    /// Skips the offered version until a newer one.
    fn skip(&self);
    /// Offers the skipped version again and checks at once.
    fn stop_skipping(&self);
    /// Turns the automatic check on or off (remembered).
    fn set_automatic(&self, schedule: Schedule);
    /// Restarts into the installed version.
    fn restart_now(&self);
    /// Hides the banner until the next start or a different version.
    fn hide_banner(&self);
}

/// The updater, shared through the context.
#[derive(Clone)]
pub struct Updates {
    /// Its state.
    pub state: Signal<UpdateState>,
    /// Its actions.
    pub actions: Rc<dyn UpdateActions>,
}

impl PartialEq for Updates {
    fn eq(&self, other: &Self) -> bool {
        self.state == other.state && Rc::ptr_eq(&self.actions, &other.actions)
    }
}

/// The updater the app provided, if this build has one.
#[must_use]
pub fn use_updates() -> Option<Updates> {
    try_use_context::<Updates>()
}
