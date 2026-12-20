/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 03:07:35.556446
+ Revised: 	2026/12/20 12:27:07.356566
*/

//! The updater's work off the UI thread: the check (thread `timtapper-update`) and the download and install
//! (thread `timtapper-update-download`), awaited by the UI through a channel. The start-up tidying is
//! [`super::tidy`].

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use dioxus::prelude::*;
use futures_util::StreamExt;
use timtapper_ui_shared::{UpdateError, UpdateState, UpdateTask};
use timtapper_updater::check::{Copy, Offer, Status, check as decide};
use timtapper_updater::download::{Download, DownloadError, Limits, Verified};
use timtapper_updater::http::Http;
use timtapper_updater::install;
use timtapper_updater::signature::trusted_keys;
use timtapper_updater::source::HttpSource;
use timtapper_updater::target::{Target, VERSION};

use super::place::{delete, discard, place};

/// What the download's thread tells the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    /// The bytes so far, and the size when the server said it.
    Bytes(u64, Option<u64>),
    /// The file is verified and goes into place: it can't be cancelled any more.
    Installing,
}

/// Where the download's thread sends its steps.
type Steps = futures_channel::mpsc::UnboundedSender<Step>;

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
    };
    match state.try_write() {
        Ok(mut current) => current.task = task,
        Err(err) => tracing::warn!(target: "timtapper::update", %err, "the download's progress isn't shown"),
    }
}

/// Downloads, verifies and installs `offer`, showing the progress in `state`.
pub(crate) async fn download_and_install(
    offer: Offer,
    cancel: Arc<AtomicBool>,
    state: Signal<UpdateState>,
) -> Result<Option<Installed>, UpdateError> {
    let (progress, mut updates) = futures_channel::mpsc::unbounded::<Step>();
    let shown = spawn(async move {
        while let Some(step) = updates.next().await {
            let downloading = state.peek().task.clone();
            if let UpdateTask::Downloading { version, .. } = downloading {
                show_step(state, version, step);
            }
        }
    });
    let page = offer.release.page.clone();
    let version = offer.release.version.to_string();
    // Quitting raises the flag and waits up to 1.5 s for this task. The download checks the flag between reads, so a
    // read in progress can outlast that wait and the process exits with a partial file; the next start's tidy_up
    // removes it (a file another run still holds locked is kept). The flag is checked once more before the swap, and
    // the swap itself doesn't check it: a plain one takes a few milliseconds, and shutdown waits for it. An elevated update's helper is a separate process, which runs on
    // after the app exits.
    let task = timtapper_lifecycle::global().register("update download", Arc::clone(&cancel));
    let job = move || {
        let _task = task;
        install_verified(&offer, cancel, &progress)
    };
    let outcome = on_thread("timtapper-update-download", job).await.unwrap_or_else(|| {
        Err(UpdateError::Download {
            version: version.clone(),
            reason: "the download stopped".into(),
            page: page.clone(),
        })
    });
    shown.cancel();
    outcome
}

fn install_verified(
    offer: &Offer,
    cancel: Arc<AtomicBool>,
    progress: &Steps,
) -> Result<Option<Installed>, UpdateError> {
    let version = offer.release.version.to_string();
    let page = offer.release.page.clone();
    let stop = Arc::clone(&cancel);
    let Some(verified) = fetch_verified(offer, cancel, progress)? else {
        return Ok(None);
    };
    tracing::info!(target: "timtapper::update", version, "update downloaded and verified");
    if !goes_into_place(&stop, progress) {
        delete(&verified.path);
        return Ok(None);
    }
    let placed = place(&verified, &version, &page);
    discard(&verified.path, &placed);
    placed.map(Some)
}

/// Whether a verified download is installed: not when it was cancelled as it finished. From here Cancel is not offered.
fn goes_into_place(cancel: &AtomicBool, progress: &Steps) -> bool {
    if cancel.load(Ordering::SeqCst) {
        return false;
    }
    let _ = progress.unbounded_send(Step::Installing); // the UI may have gone: nobody to tell
    true
}

/// Downloads `offer` into the download folder and checks it; the failure says what went wrong, for this version.
fn fetch_verified(offer: &Offer, cancel: Arc<AtomicBool>, progress: &Steps) -> Result<Option<Verified>, UpdateError> {
    let version = offer.release.version.to_string();
    let page = offer.release.page.clone();
    let failed = |reason: String| UpdateError::Download {
        version: version.clone(),
        reason,
        page: page.clone(),
    };
    let keys = trusted_keys().map_err(|e| failed(e.to_string()))?;
    let folder = install::download_folder().map_err(|e| failed(e.0))?;
    let http = Http::for_releases();
    let download = Download {
        http: &http,
        keys: &keys,
        folder: &folder,
        cancel,
        limits: Limits::RELEASE,
    };
    let mut report = progress_reporter(progress);
    settle(download.run(offer, &mut report), &version, &page)
}

/// What a download that ended says: the verified file, or `None` when the person cancelled it (no error to show), or
/// the failure for this version.
fn settle(result: Result<Verified, DownloadError>, version: &str, page: &str) -> Result<Option<Verified>, UpdateError> {
    match result {
        Ok(verified) => Ok(Some(verified)),
        Err(DownloadError::Cancelled) => Ok(None),
        Err(e) => Err(failure_of(e, version, page)),
    }
}

/// The failure a download's error stands for, as the person reads it.
fn failure_of(error: DownloadError, version: &str, page: &str) -> UpdateError {
    match error {
        DownloadError::Mismatch => UpdateError::Checksum {
            version: version.to_owned(),
        },
        unsigned @ (DownloadError::Signature(_) | DownloadError::Key(_)) => {
            // the message only says it isn't signed; which check refused it goes to the log
            tracing::warn!(target: "timtapper::update", error = %unsigned, "signature refused");
            UpdateError::Signature {
                version: version.to_owned(),
            }
        }
        other => UpdateError::Download {
            version: version.to_owned(),
            reason: other.to_string(),
            page: page.to_owned(),
        },
    }
}

/// The download's progress callback: sends the bytes to the UI once per whole percent (or per MiB without a size).
fn progress_reporter(progress: &Steps) -> impl FnMut(u64, Option<u64>) + use<'_> {
    let mut shown = (0u64, 0u64);
    move |done: u64, total: Option<u64>| {
        let step = total.map_or(done >> 20, |t| done.saturating_mul(100) / t.max(1));
        if step != shown.1 || shown.0 == 0 {
            shown = (done, step);
            let _ = progress.unbounded_send(Step::Bytes(done, total));
        }
    }
}

#[cfg(test)]
mod tests;
