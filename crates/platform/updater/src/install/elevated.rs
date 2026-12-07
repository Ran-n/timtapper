/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 02:05:29.024017
+ Revised: 	2026/12/06 03:07:36.234053
*/

//! Updating an all-users install (a folder this user can't write, such as `C:\Program Files\Timtapper`): the app
//! runs its own program again with administrator rights, as a helper (`--replace-installed <exe> <download>
//! <blake3>`, handled in `main` before any window or log). The helper copies the download beside the program,
//! checks the copy's BLAKE3 against the hash the app verified (the download folder is the user's to write, so the
//! file could have changed since), swaps it in and brings the all-users installed-app record to the new version.
//! It answers by exit code: 0 done, 1 failed, 2 swapped but the record wasn't updated.

use std::path::Path;

use super::swap::{Replacer, SwapExe};
use super::{InstallError, command_line};
use crate::registration;
use crate::signature::hashes;

/// The helper's argument.
pub const HELPER_ARG: &str = "--replace-installed";

/// How the elevated helper ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HelperOutcome {
    /// Replaced and registered.
    Done,
    /// Nothing replaced.
    Failed,
    /// Replaced, but the installed-app record wasn't updated.
    NotRegistered,
    /// The person said no to administrator rights.
    Declined,
}

impl HelperOutcome {
    const fn from_code(code: u32) -> Self {
        match code {
            0 => Self::Done,
            2 => Self::NotRegistered,
            _ => Self::Failed,
        }
    }
}

/// The helper itself; returns its exit code. `args` are the three after [`HELPER_ARG`].
#[must_use]
pub fn run_helper(args: &[String]) -> i32 {
    let [exe, download, blake3] = args else {
        tracing::error!(target: "timtapper::update", "the helper takes <exe> <download> <blake3>");
        return 1;
    };
    match replace_checked(Path::new(exe), Path::new(download), blake3) {
        Err(err) => {
            tracing::error!(target: "timtapper::update", %err, "the elevated update failed");
            1
        }
        Ok(()) => match register(Path::new(exe)) {
            Ok(()) => 0,
            Err(err) => {
                tracing::error!(target: "timtapper::update", %err, "updated, but the installed-app record wasn't");
                2
            }
        },
    }
}

fn replace_checked(exe: &Path, download: &Path, blake3: &str) -> Result<(), InstallError> {
    let mut staged = exe.as_os_str().to_owned();
    staged.push(".staged");
    let staged = std::path::PathBuf::from(staged);
    std::fs::copy(download, &staged).map_err(|e| InstallError(format!("couldn't copy the update: {e}")))?;
    let copied = std::fs::read(&staged).map_err(|e| InstallError(format!("couldn't read the copy: {e}")));
    let outcome = copied.and_then(|bytes| {
        if hashes::of(&bytes).blake3 != blake3.to_ascii_lowercase() {
            return Err(InstallError("the update changed after it was checked".into()));
        }
        SwapExe.replace(&staged, exe)
    });
    if let Err(err) = std::fs::remove_file(&staged) {
        tracing::warn!(target: "timtapper::update", %err, "the staged copy wasn't deleted");
    }
    outcome
}

/// The all-users record brought to the version the new program reports (`--version`).
fn register(exe: &Path) -> Result<(), String> {
    let out = std::process::Command::new(exe)
        .arg("--version")
        .output()
        .map_err(|e| format!("the new program didn't start: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout);
    let version = text
        .trim()
        .strip_prefix("Timtapper ")
        .and_then(|v| semver::Version::parse(v).ok())
        .ok_or_else(|| format!("the new program reported {text:?}"))?;
    let record = registration::windows::all_users();
    registration::update(record.as_ref().map(|r| r as &dyn registration::Record), exe, &version).map(drop)
}

/// Runs the helper with administrator rights and waits for it.
///
/// # Errors
/// [`InstallError`] when it couldn't be started.
pub fn elevate(exe: &Path, download: &Path, blake3: &str) -> Result<HelperOutcome, InstallError> {
    let params = command_line(&[
        HELPER_ARG.into(),
        exe.display().to_string(),
        download.display().to_string(),
        blake3.into(),
    ]);
    run_as_admin(exe, &params)
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

#[expect(
    unsafe_code,
    reason = "ShellExecuteExW with the runas verb is Windows' only way to ask for administrator rights"
)]
fn run_as_admin(exe: &Path, params: &str) -> Result<HelperOutcome, InstallError> {
    use windows_sys::Win32::Foundation::{CloseHandle, ERROR_CANCELLED, GetLastError};
    use windows_sys::Win32::System::Threading::{GetExitCodeProcess, INFINITE, WaitForSingleObject};
    use windows_sys::Win32::UI::Shell::{
        SEE_MASK_NO_CONSOLE, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_HIDE;

    let (verb, file, params) = (wide("runas"), wide(&exe.display().to_string()), wide(params));
    // every pointer in it outlives the call
    let mut info = SHELLEXECUTEINFOW {
        cbSize: u32::try_from(size_of::<SHELLEXECUTEINFOW>()).unwrap_or(u32::MAX),
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NO_CONSOLE,
        lpVerb: verb.as_ptr(),
        lpFile: file.as_ptr(),
        lpParameters: params.as_ptr(),
        nShow: SW_HIDE,
        ..Default::default()
    };
    // SAFETY: info is filled as the API asks
    if unsafe { ShellExecuteExW(&raw mut info) } == 0 {
        // SAFETY: reads this thread's last error
        let error = unsafe { GetLastError() };
        if error == ERROR_CANCELLED {
            return Ok(HelperOutcome::Declined);
        }
        return Err(InstallError(format!(
            "the update couldn't ask for administrator rights (error {error})"
        )));
    }
    let mut code = 1u32;
    // SAFETY: hProcess is the helper's handle (SEE_MASK_NOCLOSEPROCESS), waited on, read and closed once
    unsafe {
        WaitForSingleObject(info.hProcess, INFINITE);
        GetExitCodeProcess(info.hProcess, &raw mut code);
        CloseHandle(info.hProcess);
    }
    Ok(HelperOutcome::from_code(code))
}
