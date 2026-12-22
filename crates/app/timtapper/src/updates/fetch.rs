/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:18:17.385195
+ Revised: 	2026/12/22 19:31:17.967914
*/

//! The verify-and-install half of the updater's download thread: each offer is downloaded and checked, the first one
//! that verifies is put in place, and a refused offer (a bad signature or hash) hands over to the next. The thread
//! itself, its progress and the UI's state are in [`super::work`].

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use timtapper_ui_shared::UpdateError;
use timtapper_updater::check::Offer;
use timtapper_updater::download::{Download, DownloadError, Limits, Verified};
use timtapper_updater::fallback::first_accepted;
use timtapper_updater::http::Http;
use timtapper_updater::install;
use timtapper_updater::signature::trusted_keys;

use super::place::{delete, discard, place};
use super::work::{Installed, Step, Steps};

/// Whether an offer's files were refused for their signature or their hash: the next offer is tried. Any other
/// failure (network, disk, cancel) ends the attempts, since the next offer would fail the same way.
pub(super) fn is_refusal(error: &UpdateError) -> bool {
    matches!(error, UpdateError::Signature { .. } | UpdateError::Checksum { .. })
}

/// Tries each offer in order ([`first_accepted`]): the version tried last, with what came of it.
pub(super) fn install_first(
    offers: &[Offer],
    cancel: &Arc<AtomicBool>,
    progress: &Steps,
) -> (String, Result<Option<Installed>, UpdateError>) {
    let mut tried = String::new();
    let attempt = |offer: &Offer| {
        tried = offer.release.version.to_string();
        let _ = progress.unbounded_send(Step::Trying(tried.clone())); // the UI may have gone: nobody to tell
        install_verified(offer, Arc::clone(cancel), progress)
    };
    let outcome = match first_accepted(offers, attempt, is_refusal) {
        Some(Ok((_, installed))) => Ok(installed),
        Some(Err(error)) => Err(error),
        None => Err(UpdateError::Download {
            version: String::new(),
            reason: "no release to install".into(),
            page: String::new(),
        }),
    };
    (tried, outcome)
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
pub(super) fn goes_into_place(cancel: &AtomicBool, progress: &Steps) -> bool {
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
pub(super) fn settle(
    result: Result<Verified, DownloadError>,
    version: &str,
    page: &str,
) -> Result<Option<Verified>, UpdateError> {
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
