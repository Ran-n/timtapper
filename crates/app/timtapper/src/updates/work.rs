/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 03:07:35.556446
+ Revised: 	2026/12/15 14:43:27.342145
*/

//! The updater's work off the UI thread: the check (thread `timtapper-update`) and the download and install
//! (thread `timtapper-update-download`), awaited by the UI through a channel. The start-up tidying is
//! [`super::tidy`].

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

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

/// Runs `job` on a thread named `name` and waits for it without blocking the UI.
pub(crate) async fn on_thread<T: Send + 'static>(name: &str, job: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    let (tx, rx) = futures_channel::oneshot::channel();
    let started = std::thread::Builder::new().name(name.into()).spawn(move || {
        let _ = tx.send(job()); // the UI may have gone: nobody to tell
    });
    if let Err(err) = started {
        tracing::error!(target: "timtapper::update", %err, name, "no thread for the updater");
        return None;
    }
    rx.await.ok()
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

/// Shows the download's progress in `state`. The signal belongs to the app's root, so a write fails only while the app
/// is closing: that is logged, not a panic in a task still finishing.
fn show_progress(mut state: Signal<UpdateState>, version: String, done: u64, total: Option<u64>) {
    match state.try_write() {
        Ok(mut current) => current.task = UpdateTask::Downloading { version, done, total },
        Err(err) => tracing::warn!(target: "timtapper::update", %err, "the download's progress isn't shown"),
    }
}

/// Downloads, verifies and installs `offer`, showing the progress in `state`.
pub(crate) async fn download_and_install(
    offer: Offer,
    cancel: Arc<AtomicBool>,
    state: Signal<UpdateState>,
) -> Result<Installed, UpdateError> {
    let (progress, mut updates) = futures_channel::mpsc::unbounded::<(u64, Option<u64>)>();
    let shown = spawn(async move {
        while let Some((done, total)) = updates.next().await {
            let downloading = state.peek().task.clone();
            if let UpdateTask::Downloading { version, .. } = downloading {
                show_progress(state, version, done, total);
            }
        }
    });
    let page = offer.release.page.clone();
    let version = offer.release.version.to_string();
    // Quitting raises the flag and waits up to 1.5 s for this task. The download checks the flag between reads, so a
    // read in progress can outlast that wait and the process exits with a partial file; the next start's tidy_up
    // removes it (a file another run still holds locked is kept). The swap doesn't check the flag: a plain one takes
    // a few milliseconds, and shutdown waits for it. An elevated update's helper is a separate process, which runs on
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
    progress: &futures_channel::mpsc::UnboundedSender<(u64, Option<u64>)>,
) -> Result<Installed, UpdateError> {
    let version = offer.release.version.to_string();
    let page = offer.release.page.clone();
    let verified = fetch_verified(offer, cancel, progress)?;
    tracing::info!(target: "timtapper::update", version, "update downloaded and verified");
    let placed = place(&verified, &version, &page);
    discard(&verified.path, &placed);
    placed
}

/// Downloads `offer` into the download folder and checks it; the failure says what went wrong, for this version.
fn fetch_verified(
    offer: &Offer,
    cancel: Arc<AtomicBool>,
    progress: &futures_channel::mpsc::UnboundedSender<(u64, Option<u64>)>,
) -> Result<Verified, UpdateError> {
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
    download.run(offer, &mut report).map_err(|e| match e {
        DownloadError::Mismatch => UpdateError::Checksum {
            version: version.clone(),
        },
        DownloadError::Signature(_) | DownloadError::Key(_) => UpdateError::Signature {
            version: version.clone(),
        },
        other => failed(other.to_string()),
    })
}

/// The download's progress callback: sends the bytes to the UI once per whole percent (or per MiB without a size).
fn progress_reporter(
    progress: &futures_channel::mpsc::UnboundedSender<(u64, Option<u64>)>,
) -> impl FnMut(u64, Option<u64>) + use<'_> {
    let mut shown = (0u64, 0u64);
    move |done: u64, total: Option<u64>| {
        let step = total.map_or(done >> 20, |t| done.saturating_mul(100) / t.max(1));
        if step != shown.1 || shown.0 == 0 {
            shown = (done, step);
            let _ = progress.unbounded_send((done, total));
        }
    }
}

/// Deletes the download once it is placed, unless something may still read it. A handed-over APK stays: Android's
/// installer reads it after the hand-over returns, and deleting it then made every update fail with "There was a
/// problem parsing the package". An elevated helper that outlasted its wait (`HELPER_TOO_SLOW`) may still be copying
/// it, so that download stays too. Either way a later start's [`super::tidy::tidy_up`] removes it once it is old.
fn discard(download: &std::path::Path, placed: &Result<Installed, UpdateError>) {
    if keeps_download(placed) {
        tracing::info!(target: "timtapper::update", "the downloaded update is kept: it may still be in use");
        return;
    }
    if let Err(err) = std::fs::remove_file(download)
        && err.kind() != std::io::ErrorKind::NotFound
    {
        tracing::warn!(target: "timtapper::update", %err, "the downloaded update wasn't deleted");
    }
}

/// Whether the download must outlive the placing: handed to Android's installer, or left to an elevated helper that
/// may still be reading it.
fn keeps_download(placed: &Result<Installed, UpdateError>) -> bool {
    match placed {
        Ok(Installed::HandedOver) => true,
        Err(UpdateError::Replace { reason, .. }) => reason == install::HELPER_TOO_SLOW,
        _ => false,
    }
}

#[cfg(target_os = "android")]
fn place(verified: &Verified, _version: &str, page: &str) -> Result<Installed, UpdateError> {
    let apk = verified.path.as_path();
    install::hand_to_installer(apk)
        .map(|()| Installed::HandedOver)
        .map_err(|e| UpdateError::Replace {
            path: apk.display().to_string(),
            reason: e.0,
            page: page.into(),
        })
}

#[cfg(not(target_os = "android"))]
fn place(verified: &Verified, version: &str, page: &str) -> Result<Installed, UpdateError> {
    use timtapper_updater::install::{SwapExe, replace_verified};
    let exe = std::env::current_exe().map_err(|e| UpdateError::Replace {
        path: String::new(),
        reason: e.to_string(),
        page: page.into(),
    })?;
    let refused = |reason: String| UpdateError::Replace {
        path: exe.display().to_string(),
        reason,
        page: page.into(),
    };
    let folder = exe.parent().unwrap_or(&exe).to_path_buf();
    if install::needs_elevation(&folder).map_err(|e| refused(e.0))? {
        return elevated(&exe, verified, version, &refused);
    }
    replace_verified(&SwapExe, &verified.path, &verified.blake3, &exe).map_err(|e| refused(e.0))?;
    Ok(Installed::Replaced(exe))
}

#[cfg(all(windows, not(target_os = "android")))]
fn elevated(
    exe: &std::path::Path,
    verified: &Verified,
    version: &str,
    refused: &dyn Fn(String) -> UpdateError,
) -> Result<Installed, UpdateError> {
    use timtapper_updater::install::{HelperOutcome, Request, elevate};
    use timtapper_updater::target::Asset;
    let request = Request {
        exe: exe.to_path_buf(),
        download: verified.path.clone(),
        blake3: verified.blake3.clone(),
        version: version.into(),
        file: Asset::WindowsPortable.file_name(version),
        signature: verified.signature.clone(),
    };
    match elevate(&request).map_err(|e| refused(e.0))? {
        HelperOutcome::Done => Ok(Installed::Replaced(exe.to_path_buf())),
        HelperOutcome::NotRegistered => {
            // the program is new; only Windows' list of apps shows the old version until the next all-users update
            tracing::warn!(target: "timtapper::update", "updated, but the all-users installed-app record wasn't");
            Ok(Installed::Replaced(exe.to_path_buf()))
        }
        HelperOutcome::Declined => Err(refused("no permission".into())),
        HelperOutcome::Failed => Err(refused("the update failed with administrator rights".into())),
    }
}

#[cfg(not(any(windows, target_os = "android")))]
fn elevated(
    _: &std::path::Path,
    _: &Verified,
    _: &str,
    refused: &dyn Fn(String) -> UpdateError,
) -> Result<Installed, UpdateError> {
    Err(refused("the folder isn't writable".into()))
}

#[cfg(test)]
mod tests;
