/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 02:05:29.024017
+ Revised: 	2026/12/21 11:38:11.703312
*/

//! Updating an all-users install (a folder this user can't write, such as `C:\Program Files\Timtapper`): the app
//! runs its own program again with administrator rights, as a helper (`--replace-installed <exe> <download>
//! <blake3> <version> <file>`, handled in `main` before any window or log). The helper trusts none of its arguments:
//! it must be the program that runs it, the file must be this target's asset of a newer version, and the release's
//! signature (written beside the download by the app, `<download>.minisig`) must hold for the copy it makes, by a
//! built-in key. Only then does it swap the copy in and bring the all-users installed-app record to the new version.
//! It answers by exit code: 0 done, 1 failed, 2 swapped but the record wasn't updated. It runs before the app's log
//! is set up (and maybe as another Windows user, with no console), so it writes why it failed, and each failure it
//! survived, beside the download (`<download>.helper.txt`, see [`report`]); the app reads that into its own log once
//! the helper is done. Its error output carries the same lines, for a run by hand.

mod pinned;
mod report;
#[cfg(test)]
mod tests;

use std::fs::File;
use std::io::Read;
use std::panic::AssertUnwindSafe;
use std::path::{Path, PathBuf};

use super::helper_wait::{HELPER_WAIT_MS, wait_and_close};
use super::notes;
use super::swap::{Replacer, SwapExeElevated};
use super::{HELPER_TOO_SLOW, InstallError, command_line};
use crate::download::MAX_SIZE;
use crate::http::PROOF_CAP;
use crate::registration;
use crate::signature::minisign::{Signature, Statement};
use crate::signature::{PublicKey, hashes};
use crate::target::Asset;
use report::{clear_stale_report, log_report, report_failure};

/// The helper's argument.
pub const HELPER_ARG: &str = "--replace-installed";
/// What the app asks the elevated helper to put in place, and what it must prove about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    /// The program to replace (the helper refuses any other, as it must be its own).
    pub exe: PathBuf,
    /// The verified download, whose bytes the helper copies.
    pub download: PathBuf,
    /// The BLAKE3 hash the app verified the download to have.
    pub blake3: String,
    /// The release version the download is.
    pub version: String,
    /// The download's release file name.
    pub file: String,
    /// The release's `.minisig` text.
    pub signature: String,
}

/// What the helper trusts: the program it is (the one it may replace), the keys and the version it runs.
pub struct Trust<'a> {
    /// The helper's own program.
    pub me: &'a Path,
    /// The keys a signature must be by.
    pub keys: &'a [PublicKey],
    /// The version the helper runs; the update must be newer.
    pub running: &'a str,
}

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

/// The helper itself; returns its exit code. `args` are the five after [`HELPER_ARG`].
///
/// Every failure the helper survives (a copy that won't go, a deletion Windows refused) is in its report beside the
/// download, with the reason it failed, if it did: the helper has no console and no log the app reads, so the report
/// is the one way back. A run that only had notes still exits 0 or 2 and writes them.
#[must_use]
pub fn run_helper(args: &[String]) -> i32 {
    // the failures this run survives are collected for its report (`notes` keeps none outside a run)
    notes::start();
    // a panic is a failure like any other: the app must still read why, so it is caught and reported here
    let replaced = std::panic::catch_unwind(AssertUnwindSafe(|| replace_from_args(args))).unwrap_or_else(|panic| {
        Err(InstallError(format!(
            "the helper panicked: {}",
            timtapper_lifecycle::panic_text(panic.as_ref())
        )))
    });
    let (code, failure) = match replaced {
        Err(err) => (1, Some(format!("the elevated update failed: {err}"))),
        Ok(exe) => match register(&exe) {
            Ok(()) => (0, None),
            Err(err) => (2, Some(format!("updated, but the installed-app record wasn't: {err}"))),
        },
    };
    let lines: Vec<String> = failure.into_iter().chain(notes::take()).collect();
    if !lines.is_empty() {
        report_failure(args, &lines.join("\n"));
    }
    code
}

/// The helper's work: the request its arguments name, checked against the built-in keys and this program, and
/// replaced if it holds. Returns the program's path.
fn replace_from_args(args: &[String]) -> Result<PathBuf, InstallError> {
    let request = trusted_request(args)?;
    let me = std::env::current_exe().map_err(|e| InstallError(format!("the helper's program is unknown: {e}")))?;
    // compiled-in keys only: the environment, which a user can set for the administrator's copy too, is never read
    let keys = crate::signature::helper_keys().map_err(|e| InstallError(e.to_string()))?;
    let trust = Trust {
        me: &me,
        keys: &keys,
        running: crate::target::VERSION,
    };
    replace_checked(&request, &trust)?;
    Ok(request.exe)
}

/// The request from the helper's arguments, with its signature read from `<download>.minisig`.
fn trusted_request(args: &[String]) -> Result<Request, InstallError> {
    let [exe, download, blake3, version, file] = args else {
        return Err(InstallError(
            "the helper takes <exe> <download> <blake3> <version> <file>".into(),
        ));
    };
    let download = PathBuf::from(download);
    let signature = read_signature(&download)?;
    Ok(Request {
        exe: PathBuf::from(exe),
        download,
        blake3: blake3.clone(),
        version: version.clone(),
        file: file.clone(),
        signature,
    })
}

/// The release's signature the app wrote beside the download, read at most [`PROOF_CAP`] bytes (the size the app
/// allows every signature text): the download folder is the user's to write, so the file may be anything.
fn read_signature(download: &Path) -> Result<String, InstallError> {
    let bytes = read_capped(&signature_path(download), PROOF_CAP)?;
    String::from_utf8(bytes).map_err(|e| InstallError(format!("the release's signature isn't text: {e}")))
}

/// The bytes of `path`, if there are no more than `cap` of them; a longer file is refused without reading on.
fn read_capped(path: &Path, cap: u64) -> Result<Vec<u8>, InstallError> {
    let file = File::open(path).map_err(|e| InstallError(format!("the release's signature couldn't be read: {e}")))?;
    let mut bytes = Vec::new();
    file.take(cap.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|e| InstallError(format!("the release's signature couldn't be read: {e}")))?;
    if u64::try_from(bytes.len()).is_ok_and(|len| len > cap) {
        return Err(InstallError(format!("the release's signature is over {cap} bytes")));
    }
    Ok(bytes)
}

/// `<download>.minisig`: where the app writes the release's signature for the helper to read.
#[must_use]
pub fn signature_path(download: &Path) -> PathBuf {
    let mut name = download.as_os_str().to_owned();
    name.push(".minisig");
    PathBuf::from(name)
}

/// Checks the request against `trust` and, only if all of it holds, swaps the verified copy in: the program is the
/// helper itself, the file is this target's asset of a newer version, and the copy's bytes are the ones the release's
/// signature states, by a trusted key.
///
/// # Errors
/// [`InstallError`] saying what refused it; the program is then as it was.
pub fn replace_checked(request: &Request, trust: &Trust) -> Result<(), InstallError> {
    check_target(request, trust)?;
    let mut staged = request.exe.as_os_str().to_owned();
    staged.push(".staged");
    let staged = PathBuf::from(staged);
    let outcome = stage_verified(request, trust, &staged)
        .and_then(|()| SwapExeElevated.replace(&staged, &request.exe, &request.blake3));
    match std::fs::remove_file(&staged) {
        Ok(()) => {}
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {} // the copy never started
        Err(err) => notes::note(format!("the staged copy {} wasn't deleted: {err}", staged.display())),
    }
    outcome
}

/// Refuses any program but the helper's own, any file but this target's asset of a newer version.
fn check_target(request: &Request, trust: &Trust) -> Result<(), InstallError> {
    let same = |a: &Path, b: &Path| -> Result<bool, InstallError> {
        let canon = |p: &Path| std::fs::canonicalize(p).map_err(|e| InstallError(format!("{}: {e}", p.display())));
        Ok(canon(a)? == canon(b)?)
    };
    if !same(&request.exe, trust.me)? {
        return Err(InstallError(format!(
            "{} isn't the program that runs the helper",
            request.exe.display()
        )));
    }
    let expected = Asset::WindowsPortable.file_name(&request.version);
    if request.file != expected {
        return Err(InstallError(format!(
            "{} isn't this program's update ({expected})",
            request.file
        )));
    }
    let newer = |text: &str| semver::Version::parse(text).ok();
    match (newer(&request.version), newer(trust.running)) {
        (Some(new), Some(running)) if new > running => Ok(()),
        _ => Err(InstallError(format!(
            "{} isn't newer than the running {}",
            request.version, trust.running
        ))),
    }
}

/// Copies the download to `staged` and checks the copy: its BLAKE3 is the app's, and the release's signature holds
/// for its bytes and for this request's version and file.
fn stage_verified(request: &Request, trust: &Trust, staged: &Path) -> Result<(), InstallError> {
    copy_capped(&request.download, staged, MAX_SIZE)?;
    let bytes = std::fs::read(staged).map_err(|e| InstallError(format!("couldn't read the copy: {e}")))?;
    let digests = hashes::of(&bytes);
    if digests.blake3 != request.blake3.to_ascii_lowercase() {
        return Err(InstallError("the update changed after it was checked".into()));
    }
    let statement = Statement {
        version: request.version.clone(),
        file: request.file.clone(),
        blake3: digests.blake3,
    };
    let signature = Signature::parse(&request.signature).map_err(|e| InstallError(e.to_string()))?;
    let key = signature
        .accept(trust.keys, &statement)
        .map_err(|e| InstallError(e.to_string()))?;
    signature
        .check_file(&key, &digests.blake2b)
        .map_err(|e| InstallError(e.to_string()))
}

/// Copies `from` to `to`, reading no more than `cap` bytes of it: a longer file is refused (the copy is then cut
/// short, and the caller deletes it). The cap is checked on the bytes read, not on a size taken beforehand, since the
/// download folder is the user's to write.
fn copy_capped(from: &Path, to: &Path, cap: u64) -> Result<(), InstallError> {
    let mut source = File::open(from).map_err(|e| InstallError(format!("couldn't copy the update: {e}")))?;
    let mut target = File::create(to).map_err(|e| InstallError(format!("couldn't copy the update: {e}")))?;
    let copied = std::io::copy(&mut (&mut source).take(cap.saturating_add(1)), &mut target)
        .map_err(|e| InstallError(format!("couldn't copy the update: {e}")))?;
    if copied > cap {
        return Err(InstallError(format!("the update is over {cap} bytes")));
    }
    Ok(())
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
                let stopped = child
                    .kill()
                    .map_or_else(|err| format!("; it wasn't stopped: {err}"), |()| String::new());
                return Err(format!("the new program didn't answer --version{stopped}"));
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

/// Runs the helper with administrator rights and waits for it. The release's signature is written beside the download
/// for it to read, and removed once it has ended.
///
/// # Errors
/// [`InstallError`] when the signature couldn't be written or the helper couldn't be started.
pub fn elevate(request: &Request) -> Result<HelperOutcome, InstallError> {
    let sidecar = signature_path(&request.download);
    std::fs::write(&sidecar, &request.signature)
        .map_err(|e| InstallError(format!("the signature couldn't be saved beside the update: {e}")))?;
    let params = command_line(&[
        HELPER_ARG.into(),
        request.exe.display().to_string(),
        request.download.display().to_string(),
        request.blake3.clone(),
        request.version.clone(),
        request.file.clone(),
    ]);
    clear_stale_report(&request.download);
    let outcome = run_as_admin(&request.exe, &params);
    remove_sidecar(&sidecar);
    let reported = log_report(&request.download);
    if matches!(outcome, Ok(HelperOutcome::Failed)) && !reported {
        tracing::error!(target: "timtapper::update", "the elevated update failed and the helper left no report");
    }
    outcome
}

/// Deletes the signature file the helper read; a failure is logged, the update's own outcome stands.
fn remove_sidecar(sidecar: &Path) {
    match std::fs::remove_file(sidecar) {
        Ok(()) => {}
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
        Err(err) => tracing::warn!(target: "timtapper::update", %err, "the update's signature file wasn't deleted"),
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

#[expect(
    unsafe_code,
    reason = "ShellExecuteExW with the runas verb is Windows' only way to ask for administrator rights"
)]
fn run_as_admin(exe: &Path, params: &str) -> Result<HelperOutcome, InstallError> {
    use windows_sys::Win32::Foundation::{ERROR_CANCELLED, GetLastError};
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
    // SAFETY: hProcess is the helper's handle (SEE_MASK_NOCLOSEPROCESS), closed once here, after its wait
    let code = unsafe { wait_and_close(info.hProcess) }?;
    code.map(HelperOutcome::from_code).ok_or_else(|| {
        tracing::warn!(
            target: "timtapper::update",
            minutes = HELPER_WAIT_MS / 60_000,
            "the elevated update was still running: it is left as it is and the app stops waiting"
        );
        InstallError(HELPER_TOO_SLOW.to_owned())
    })
}
