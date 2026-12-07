/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 03:07:35.556446
+ Revised: 	2026/12/07 14:59:22.362750
*/

//! The updater's work off the UI thread: the check (thread `timtapper-update`) and the download and install
//! (thread `timtapper-update-download`), awaited by the UI through a channel; plus the start-up tidying.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use dioxus::prelude::*;
use futures_util::StreamExt;
use timtapper_ui_shared::{UpdateError, UpdateState, UpdateTask};
use timtapper_updater::check::{Copy, Offer, Status, check as decide};
use timtapper_updater::download::{Download, DownloadError, Limits};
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

/// Downloads, verifies and installs `offer`, showing the progress in `state`.
pub(crate) async fn download_and_install(
    offer: Offer,
    cancel: Arc<AtomicBool>,
    mut state: Signal<UpdateState>,
) -> Result<Installed, UpdateError> {
    let (progress, mut updates) = futures_channel::mpsc::unbounded::<(u64, Option<u64>)>();
    let shown = spawn(async move {
        while let Some((done, total)) = updates.next().await {
            let downloading = state.peek().task.clone();
            if let UpdateTask::Downloading { version, .. } = downloading {
                state.write().task = UpdateTask::Downloading { version, done, total };
            }
        }
    });
    let page = offer.release.page.clone();
    let version = offer.release.version.to_string();
    // quitting cancels it and waits for it to end: a partial download is removed, an exe swap finishes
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
    let mut shown = (0u64, 0u64);
    let mut report = |done: u64, total: Option<u64>| {
        // once per whole percent, or per MiB without a size
        let step = total.map_or(done >> 20, |t| done.saturating_mul(100) / t.max(1));
        if step != shown.1 || shown.0 == 0 {
            shown = (done, step);
            let _ = progress.unbounded_send((done, total));
        }
    };
    let verified = download.run(offer, &mut report).map_err(|e| match e {
        DownloadError::Mismatch => UpdateError::Checksum {
            version: version.clone(),
        },
        DownloadError::Signature(_) | DownloadError::Key(_) => UpdateError::Signature {
            version: version.clone(),
        },
        other => failed(other.to_string()),
    })?;
    tracing::info!(target: "timtapper::update", version, "update downloaded and verified");
    let placed = place(&verified.path, &verified.blake3, &page);
    discard(&verified.path, &placed);
    placed
}

/// Deletes the download once it is placed, unless it was handed to Android's installer: that reads the APK after
/// the hand-over returns, and deleting it then made every update fail with "There was a problem parsing the
/// package". A handed-over APK stays; a later start's [`tidy_up`] removes it once it is old.
fn discard(download: &std::path::Path, placed: &Result<Installed, UpdateError>) {
    if !matches!(placed, Ok(Installed::HandedOver))
        && let Err(err) = std::fs::remove_file(download)
        && err.kind() != std::io::ErrorKind::NotFound
    {
        tracing::warn!(target: "timtapper::update", %err, "the downloaded update wasn't deleted");
    }
}

#[cfg(target_os = "android")]
fn place(apk: &std::path::Path, _blake3: &str, page: &str) -> Result<Installed, UpdateError> {
    install::hand_to_installer(apk)
        .map(|()| Installed::HandedOver)
        .map_err(|e| UpdateError::Replace {
            path: apk.display().to_string(),
            reason: e.0,
            page: page.into(),
        })
}

#[cfg(not(target_os = "android"))]
fn place(download: &std::path::Path, blake3: &str, page: &str) -> Result<Installed, UpdateError> {
    use timtapper_updater::install::{Replacer, SwapExe};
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
        return elevated(&exe, download, blake3, &refused);
    }
    SwapExe.replace(download, &exe).map_err(|e| refused(e.0))?;
    Ok(Installed::Replaced(exe))
}

#[cfg(all(windows, not(target_os = "android")))]
fn elevated(
    exe: &std::path::Path,
    download: &std::path::Path,
    blake3: &str,
    refused: &dyn Fn(String) -> UpdateError,
) -> Result<Installed, UpdateError> {
    use timtapper_updater::install::{HelperOutcome, elevate};
    match elevate(exe, download, blake3).map_err(|e| refused(e.0))? {
        HelperOutcome::Done | HelperOutcome::NotRegistered => Ok(Installed::Replaced(exe.to_path_buf())),
        HelperOutcome::Declined => Err(refused("no permission".into())),
        HelperOutcome::Failed => Err(refused("the update failed with administrator rights".into())),
    }
}

#[cfg(not(any(windows, target_os = "android")))]
fn elevated(
    _: &std::path::Path,
    _: &std::path::Path,
    _: &str,
    refused: &dyn Fn(String) -> UpdateError,
) -> Result<Installed, UpdateError> {
    Err(refused("the folder isn't writable".into()))
}

/// At start: downloads left by an earlier run, the program an earlier update moved aside, and (Windows) the
/// installed-app record brought to this version.
pub(crate) fn tidy_up() {
    if let Ok(folder) = install::download_folder() {
        install::clean_leftovers(&folder);
    }
    #[cfg(not(target_os = "android"))]
    if let Ok(exe) = std::env::current_exe() {
        install::clean_old_copies(&exe);
        #[cfg(windows)]
        register(&exe);
    }
}

#[cfg(windows)]
fn register(exe: &std::path::Path) {
    use timtapper_updater::registration::{self, Record};
    let Ok(version) = semver::Version::parse(VERSION) else {
        return;
    };
    let record = registration::windows::per_user();
    match registration::update(record.as_ref().map(|r| r as &dyn Record), exe, &version) {
        Ok(done) => tracing::info!(target: "timtapper::update", ?done, "installed-app record"),
        Err(err) => tracing::warn!(target: "timtapper::update", %err, "the installed-app record wasn't updated"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn download(dir: &std::path::Path) -> PathBuf {
        let file = dir.join("timtapper-update-1.apk");
        std::fs::write(&file, b"apk").expect("download");
        file
    }

    #[test]
    fn a_download_handed_to_android_stays_for_its_installer_to_read() {
        let dir = tempfile::tempdir().expect("dir");
        let file = download(dir.path());
        discard(&file, &Ok(Installed::HandedOver));
        assert!(file.is_file());
    }

    #[test]
    fn a_placed_or_refused_download_is_deleted() {
        let dir = tempfile::tempdir().expect("dir");
        let file = download(dir.path());
        discard(&file, &Ok(Installed::Replaced(dir.path().join("timtapper.exe"))));
        assert!(!file.exists());
        let file = download(dir.path());
        discard(
            &file,
            &Err(UpdateError::Checksum {
                version: "1.6.0".into(),
            }),
        );
        assert!(!file.exists());
    }

    #[test]
    fn a_download_already_gone_is_no_error() {
        let dir = tempfile::tempdir().expect("dir");
        discard(
            &dir.path().join("gone.apk"),
            &Ok(Installed::Replaced(dir.path().join("timtapper.exe"))),
        );
    }
}
