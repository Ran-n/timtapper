/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 03:07:35.556446
+ Revised: 	2026/12/22 19:31:17.503353
*/

//! The updater's work off the UI thread: the check (thread `timtapper-update`) and the download and install
//! (thread `timtapper-update-download`), awaited by the UI through a channel. The verify-and-install steps are in
//! [`super::fetch`]; the start-up tidying is [`super::tidy`].

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use dioxus::prelude::*;
use futures_util::StreamExt;
use timtapper_ui_shared::{UpdateError, UpdateState, UpdateStatus, UpdateTask};
use timtapper_updater::check::{Copy, Offer, Status, check as decide};
use timtapper_updater::source::HttpSource;
use timtapper_updater::target::{Target, VERSION};

use super::fetch::install_first;

/// What the download's thread tells the UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Step {
    /// The bytes so far, and the size when the server said it.
    Bytes(u64, Option<u64>),
    /// The file is verified and goes into place: it can't be cancelled any more.
    Installing,
    /// The offer of this version didn't verify: the next one (this version) is tried.
    Trying(String),
}

/// Where the download's thread sends its steps.
pub(super) type Steps = futures_channel::mpsc::UnboundedSender<Step>;

/// Where an installed update went.
pub(crate) enum Installed {
    /// The program was replaced; this is it, to start again.
    #[cfg_attr(
        target_os = "android",
        expect(dead_code, reason = "Android's installer replaces the app")
    )]
    Replaced(PathBuf),
    /// Android's installer has it.
    #[cfg_attr(
        all(not(target_os = "android"), not(test)),
        expect(dead_code, reason = "only Android hands an update over (the tests build one too)")
    )]
    HandedOver,
}

/// Runs `job` on a thread named `name` and waits for it without blocking the UI. `None` when the thread couldn't
/// start or the job panicked; a panic is logged with its message (see [`run_logged`]).
pub(crate) async fn on_thread<T: Send + 'static>(name: &str, job: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    let (tx, rx) = futures_channel::oneshot::channel();
    let logged_as = name.to_owned();
    let started = std::thread::Builder::new().name(name.into()).spawn(move || {
        if let Some(value) = run_logged(&logged_as, job) {
            let _ = tx.send(value); // the UI may have gone: nobody to tell
        }
    });
    if let Err(err) = started {
        tracing::error!(target: "timtapper::update", %err, name, "no thread for the updater");
        return None;
    }
    rx.await.ok()
}

/// Runs `job`; a panic in it is logged with its message and thread name, and gives `None` (the caller then says what
/// stopped). Without this a panicked job left only "the check crashed" with no line in the log.
fn run_logged<T>(thread: &str, job: impl FnOnce() -> T) -> Option<T> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(job)) {
        Ok(value) => Some(value),
        Err(payload) => {
            let message = timtapper_lifecycle::panic_text(payload.as_ref());
            tracing::error!(target: "timtapper::update", thread, message, "the updater's work panicked");
            None
        }
    }
}

/// Asks both forges.
pub(crate) async fn check(target: Target, skipped: Option<semver::Version>) -> Status {
    let copy = Copy {
        target: Some(target),
        version: semver::Version::parse(VERSION).unwrap_or_else(|_| semver::Version::new(0, 0, 0)),
        skipped,
    };
    on_thread("timtapper-update", move || decide(&HttpSource::both(), &copy))
        .await
        .unwrap_or_else(|| Status::Failed(vec![("timtapper".into(), "the check crashed".into())]))
}

/// Shows `step` of the update to `version` in `state`. The signal belongs to the app's root, so a write fails only while the app
/// is closing: that is logged, not a panic in a task still finishing.
fn show_step(mut state: Signal<UpdateState>, version: String, step: Step) {
    let task = match step {
        Step::Bytes(done, total) => UpdateTask::Downloading { version, done, total },
        Step::Installing => UpdateTask::Installing { version },
        Step::Trying(next) => UpdateTask::Downloading {
            version: next,
            done: 0,
            total: None,
        },
    };
    match state.try_write() {
        Ok(mut current) => {
            // the banner names the version really being installed, which a fallback can make older than offered
            if let (UpdateStatus::Available { version: shown, .. }, UpdateTask::Downloading { version, .. }) =
                (&mut current.status, &task)
            {
                shown.clone_from(version);
            }
            current.task = task;
        }
        Err(err) => tracing::warn!(target: "timtapper::update", %err, "the download's progress isn't shown"),
    }
}

/// Downloads, verifies and installs the first of `offers` (newest first) that verifies, showing the progress in
/// `state`. Returns the version tried last, with the outcome: the version installed, or the failure to show.
pub(crate) async fn download_and_install(
    offers: Vec<Offer>,
    cancel: Arc<AtomicBool>,
    state: Signal<UpdateState>,
) -> (String, Result<Option<Installed>, UpdateError>) {
    let (progress, mut updates) = futures_channel::mpsc::unbounded::<Step>();
    let shown = spawn(async move {
        while let Some(step) = updates.next().await {
            let downloading = state.peek().task.clone();
            if let UpdateTask::Downloading { version, .. } = downloading {
                show_step(state, version, step);
            }
        }
    });
    let page = offers
        .first()
        .map(|offer| offer.release.page.clone())
        .unwrap_or_default();
    let version = offers
        .first()
        .map(|offer| offer.release.version.to_string())
        .unwrap_or_default();
    // Quitting raises the flag and waits up to 1.5 s for this task. The download checks the flag between reads, so a
    // read in progress can outlast that wait and the process exits with a partial file; the next start's tidy_up
    // removes it (a file another run still holds locked is kept). The flag is checked once more before the swap, and
    // the swap itself doesn't check it: a plain one takes a few milliseconds, and shutdown waits for it. An elevated update's helper is a separate process, which runs on
    // after the app exits.
    let task = timtapper_lifecycle::global().register("update download", Arc::clone(&cancel));
    let job = move || {
        let _task = task;
        install_first(&offers, &cancel, &progress)
    };
    let outcome = on_thread("timtapper-update-download", job).await.unwrap_or_else(|| {
        let failed = UpdateError::Download {
            version: version.clone(),
            reason: "the download stopped".into(),
            page: page.clone(),
        };
        (version.clone(), Err(failed))
    });
    shown.cancel();
    outcome
}

#[cfg(test)]
mod tests;
