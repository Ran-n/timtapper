/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 02:05:29.024017
+ Revised: 	2026/12/14 20:47:51.921610
*/

//! Updating an all-users install (a folder this user can't write, such as `C:\Program Files\Timtapper`): the app
//! runs its own program again with administrator rights, as a helper (`--replace-installed <exe> <download>
//! <blake3>`, handled in `main` before any window or log). The helper copies the download beside the program,
//! checks the copy's BLAKE3 against the hash the app verified (the download folder is the user's to write, so the
//! file could have changed since), swaps it in and brings the all-users installed-app record to the new version.
//! It answers by exit code: 0 done, 1 failed, 2 swapped but the record wasn't updated. It runs before the app's log
//! is set up (and maybe as another Windows user), so it writes why it failed beside the download
//! (`<download>.helper.txt`), which the app reads into its own log once the helper is done.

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
    let report = report_path(Path::new(download));
    match replace_checked(Path::new(exe), Path::new(download), blake3) {
        Err(err) => {
            write_report(&report, &format!("the elevated update failed: {err}"));
            1
        }
        Ok(()) => match register(Path::new(exe)) {
            Ok(()) => 0,
            Err(err) => {
                write_report(&report, &format!("updated, but the installed-app record wasn't: {err}"));
                2
            }
        },
    }
}

/// Where the helper writes why it failed, for the app to log.
fn report_path(download: &Path) -> std::path::PathBuf {
    let mut name = download.as_os_str().to_owned();
    name.push(".helper.txt");
    std::path::PathBuf::from(name)
}

fn write_report(report: &Path, text: &str) {
    tracing::error!(target: "timtapper::update", text);
    // the exit code still says it failed when even this can't be written
    if let Err(err) = std::fs::write(report, text) {
        tracing::error!(target: "timtapper::update", %err, "the helper's report wasn't written");
    }
}

/// The helper's report, if it wrote one, logged in the app's own log and deleted.
fn log_report(download: &Path) {
    let report = report_path(download);
    match std::fs::read_to_string(&report) {
        Ok(text) => {
            tracing::warn!(target: "timtapper::update", helper = %text.trim(), "the elevated helper reported");
            if let Err(err) = std::fs::remove_file(&report) {
                tracing::warn!(target: "timtapper::update", %err, "the helper's report wasn't deleted");
            }
        }
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
        Err(err) => tracing::warn!(target: "timtapper::update", %err, "the helper's report couldn't be read"),
    }
}

fn replace_checked(exe: &Path, download: &Path, blake3: &str) -> Result<(), InstallError> {
    let mut staged = exe.as_os_str().to_owned();
    staged.push(".staged");
    let staged = std::path::PathBuf::from(staged);
    let copied = std::fs::copy(download, &staged)
        .map_err(|e| InstallError(format!("couldn't copy the update: {e}")))
        .and_then(|_| std::fs::read(&staged).map_err(|e| InstallError(format!("couldn't read the copy: {e}"))));
    let outcome = copied.and_then(|bytes| {
        if hashes::of(&bytes).blake3 != blake3.to_ascii_lowercase() {
            return Err(InstallError("the update changed after it was checked".into()));
        }
        SwapExe.replace(&staged, exe)
    });
    match std::fs::remove_file(&staged) {
        Ok(()) => {}
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {} // the copy never started
        Err(err) => tracing::warn!(target: "timtapper::update", %err, "the staged copy wasn't deleted"),
    }
    outcome
}

/// The all-users record brought to the version the new program reports (`--version`).
fn register(exe: &Path) -> Result<(), String> {
    let text = version_of(exe)?;
    let version = text
        .trim()
        .strip_prefix("Timtapper ")
        .and_then(|v| semver::Version::parse(v).ok())
        .ok_or_else(|| format!("the new program reported {text:?}"))?;
    let record = registration::windows::all_users();
    registration::update(record.as_ref().map(|r| r as &dyn registration::Record), exe, &version).map(drop)
}

/// How long the new program has to answer `--version`.
const VERSION_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);

/// What the program at `exe` prints for `--version`; one that doesn't answer in [`VERSION_TIMEOUT`] is stopped.
fn version_of(exe: &Path) -> Result<String, String> {
    use std::io::Read;
    let mut child = std::process::Command::new(exe)
        .arg("--version")
        .stdout(std::process::Stdio::piped())
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|e| format!("the new program didn't start: {e}"))?;
    let deadline = std::time::Instant::now() + VERSION_TIMEOUT;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if std::time::Instant::now() < deadline => {
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            Ok(None) => {
                if let Err(err) = child.kill() {
                    tracing::warn!(target: "timtapper::update", %err, "the silent new program wasn't stopped");
                }
                return Err("the new program didn't answer --version".into());
            }
            Err(e) => return Err(format!("the new program couldn't be waited for: {e}")),
        }
    }
    let mut text = String::new();
    if let Some(mut out) = child.stdout.take() {
        out.read_to_string(&mut text)
            .map_err(|e| format!("the new program's answer couldn't be read: {e}"))?;
    }
    Ok(text)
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
    let outcome = run_as_admin(exe, &params);
    log_report(download);
    outcome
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
