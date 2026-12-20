/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 15:46:45.008596
+ Revised: 	2026/12/20 12:27:07.294960
*/

//! Putting a verified download in place (the program replaced, or Android's installer handed the APK), and deciding
//! what becomes of the download afterwards: a per-user swap, an elevated helper for an all-users install, or
//! Android's installer. The download and install threads ([`super::work`]) call these.

use timtapper_ui_shared::UpdateError;
use timtapper_updater::download::Verified;
use timtapper_updater::install;

use super::work::Installed;

/// Deletes the download once it is placed, unless something may still read it. A handed-over APK stays: Android's
/// installer reads it after the hand-over returns, and deleting it then made every update fail with "There was a
/// problem parsing the package". An elevated helper that outlasted its wait (`HELPER_TOO_SLOW`) may still be copying
/// it, so that download stays too. Either way a later start's [`super::tidy::tidy_up`] removes it once it is old.
pub(super) fn discard(download: &std::path::Path, placed: &Result<Installed, UpdateError>) {
    if keeps_download(placed) {
        tracing::info!(target: "timtapper::update", "the downloaded update is kept: it may still be in use");
        return;
    }
    delete(download);
}

/// Deletes the download; one already gone is fine.
pub(super) fn delete(download: &std::path::Path) {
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
pub(super) fn place(verified: &Verified, _version: &str, page: &str) -> Result<Installed, UpdateError> {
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
pub(super) fn place(verified: &Verified, version: &str, page: &str) -> Result<Installed, UpdateError> {
    use timtapper_updater::install::{SwapExe, replace_verified};
    let exe = std::env::current_exe().map_err(|e| UpdateError::Replace {
        // the system won't say where the program is: name it as it was started
        path: std::env::args().next().unwrap_or_else(|| "timtapper".to_owned()),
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
