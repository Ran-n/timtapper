/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 02:05:29.024017
+ Revised: 	2026/12/15 13:11:29.245626
*/

//! Updating an all-users install (a folder this user can't write, such as `C:\Program Files\Timtapper`): the app
//! runs its own program again with administrator rights, as a helper (`--replace-installed <exe> <download>
//! <blake3> <version> <file>`, handled in `main` before any window or log). The helper trusts none of its arguments:
//! it must be the program that runs it, the file must be this target's asset of a newer version, and the release's
//! signature (written beside the download by the app, `<download>.minisig`) must hold for the copy it makes, by a
//! built-in key. Only then does it swap the copy in and bring the all-users installed-app record to the new version.
//! It answers by exit code: 0 done, 1 failed, 2 swapped but the record wasn't updated. It runs before the app's log
//! is set up (and maybe as another Windows user), so it writes why it failed beside the download
//! (`<download>.helper.txt`), which the app reads into its own log once the helper is done.

use std::panic::AssertUnwindSafe;
use std::path::{Path, PathBuf};

use super::swap::{Replacer, SwapExeElevated};
use super::{InstallError, command_line};
use crate::registration;
use crate::signature::minisign::{Signature, Statement};
use crate::signature::{PublicKey, hashes};
use crate::target::Asset;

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
#[must_use]
pub fn run_helper(args: &[String]) -> i32 {
    let download = args.get(1);
    // a panic is a failure like any other: the app must still read why, so it is caught and reported here
    let replaced = std::panic::catch_unwind(AssertUnwindSafe(|| replace_from_args(args))).unwrap_or_else(|panic| {
        Err(InstallError(format!(
            "the helper panicked: {}",
            panic_text(panic.as_ref())
        )))
    });
    match replaced {
        Err(err) => {
            report_failure(download, &format!("the elevated update failed: {err}"));
            1
        }
        Ok(exe) => match register(&exe) {
            Ok(()) => 0,
            Err(err) => {
                report_failure(
                    download,
                    &format!("updated, but the installed-app record wasn't: {err}"),
                );
                2
            }
        },
    }
}

/// The text of a panic's payload (a `&str` or a `String`, as `panic!` makes them).
fn panic_text(payload: &(dyn std::any::Any + Send)) -> &str {
    payload
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("no message")
}

/// Logs why the helper failed and, when its download is named, writes it beside the download for the app.
fn report_failure(download: Option<&String>, text: &str) {
    if let Some(download) = download {
        write_report(&report_path(Path::new(download)), text);
    } else {
        tracing::error!(target: "timtapper::update", text);
    }
}

/// The helper's work: the request its arguments name, checked against the built-in keys and this program, and
/// replaced if it holds. Returns the program's path.
fn replace_from_args(args: &[String]) -> Result<PathBuf, InstallError> {
    let request = trusted_request(args)?;
    let me = std::env::current_exe().map_err(|e| InstallError(format!("the helper's program is unknown: {e}")))?;
    // the built-in keys only: a debug build's override never reaches the administrator's copy
    let keys = crate::signature::built_in_keys().map_err(|e| InstallError(e.to_string()))?;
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
    let signature = std::fs::read_to_string(signature_path(&download))
        .map_err(|e| InstallError(format!("the release's signature couldn't be read: {e}")))?;
    Ok(Request {
        exe: PathBuf::from(exe),
        download,
        blake3: blake3.clone(),
        version: version.clone(),
        file: file.clone(),
        signature,
    })
}

/// `<download>.minisig`: where the app writes the release's signature for the helper to read.
#[must_use]
pub fn signature_path(download: &Path) -> PathBuf {
    let mut name = download.as_os_str().to_owned();
    name.push(".minisig");
    PathBuf::from(name)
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
    let outcome = stage_verified(request, trust, &staged).and_then(|()| SwapExeElevated.replace(&staged, &request.exe));
    match std::fs::remove_file(&staged) {
        Ok(()) => {}
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {} // the copy never started
        Err(err) => tracing::warn!(target: "timtapper::update", %err, "the staged copy wasn't deleted"),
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
    std::fs::copy(&request.download, staged).map_err(|e| InstallError(format!("couldn't copy the update: {e}")))?;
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
    let outcome = run_as_admin(&request.exe, &params);
    remove_sidecar(&sidecar);
    log_report(&request.download);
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

/// How long the app waits for the helper. A copy and a few hash checks take seconds; ten minutes covers a slow disk
/// or a person who answers a second prompt. Past it the app stops waiting rather than hang on a helper it can't see.
const HELPER_WAIT_MS: u32 = 10 * 60 * 1000;

/// The reason given when the helper outlasts [`HELPER_WAIT_MS`]; the UI translates it.
pub const HELPER_TOO_SLOW: &str = "the update with administrator rights took too long";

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
    let code = unsafe { wait_and_close(info.hProcess) };
    code.map(HelperOutcome::from_code).ok_or_else(|| {
        tracing::warn!(
            target: "timtapper::update",
            minutes = HELPER_WAIT_MS / 60_000,
            "the elevated update was still running: it is left as it is and the app stops waiting"
        );
        InstallError(HELPER_TOO_SLOW.to_owned())
    })
}

/// Waits for the helper up to [`HELPER_WAIT_MS`] and closes its handle; its exit code, or `None` if it was still
/// running.
///
/// # Safety
/// `process` is an open process handle owned by the caller, not used after this.
#[expect(unsafe_code, reason = "waits on and closes a process handle")]
unsafe fn wait_and_close(process: windows_sys::Win32::Foundation::HANDLE) -> Option<u32> {
    use windows_sys::Win32::Foundation::CloseHandle;
    // SAFETY: the caller's handle is open
    let finished = unsafe { wait_for_helper(process, HELPER_WAIT_MS) };
    // SAFETY: the helper has ended, and the handle is still open
    let code = finished.then(|| unsafe { exit_code(process) });
    // SAFETY: as above; the handle is not used after this
    unsafe { CloseHandle(process) };
    code
}

/// Waits up to `timeout_ms` for `process`; whether it ended.
///
/// # Safety
/// `process` is a process handle this thread may wait on.
#[expect(
    unsafe_code,
    reason = "WaitForSingleObject on the helper's process handle, which the caller owns"
)]
unsafe fn wait_for_helper(process: windows_sys::Win32::Foundation::HANDLE, timeout_ms: u32) -> bool {
    use windows_sys::Win32::Foundation::WAIT_OBJECT_0;
    use windows_sys::Win32::System::Threading::WaitForSingleObject;
    // SAFETY: the caller's contract
    unsafe { WaitForSingleObject(process, timeout_ms) == WAIT_OBJECT_0 }
}

/// The helper's exit code, once it has ended; 1 when the API doesn't give one (a failure, as before).
///
/// # Safety
/// `process` is a process handle this thread may query, and it has ended.
#[expect(
    unsafe_code,
    reason = "GetExitCodeProcess on the helper's process handle, which the caller owns"
)]
unsafe fn exit_code(process: windows_sys::Win32::Foundation::HANDLE) -> u32 {
    use windows_sys::Win32::System::Threading::GetExitCodeProcess;
    let mut code = 1u32;
    // SAFETY: the caller's contract; `code` is written through a valid pointer
    unsafe { GetExitCodeProcess(process, &raw mut code) };
    code
}

#[cfg(test)]
mod tests {
    use std::os::windows::io::AsRawHandle;
    use std::process::Command;

    use super::{panic_text, wait_for_helper};

    #[test]
    fn a_panic_is_reported_with_its_message_whatever_its_payload_type() {
        let text: Box<dyn std::any::Any + Send> = Box::new("a fixed message");
        let owned: Box<dyn std::any::Any + Send> = Box::new(String::from("a formatted message"));
        let other: Box<dyn std::any::Any + Send> = Box::new(7u8);
        assert_eq!(panic_text(text.as_ref()), "a fixed message");
        assert_eq!(panic_text(owned.as_ref()), "a formatted message");
        assert_eq!(panic_text(other.as_ref()), "no message");
    }

    #[test]
    #[expect(unsafe_code, reason = "the wait is the code under test, on a child process's handle")]
    fn a_wait_gives_up_on_a_running_process_and_ends_once_it_has_ended() {
        let mut child = Command::new("ping")
            .args(["-n", "60", "127.0.0.1"])
            .stdout(std::process::Stdio::null())
            .spawn()
            .expect("ping starts");
        let handle: windows_sys::Win32::Foundation::HANDLE = child.as_raw_handle();
        // SAFETY: the child's handle, open until the wait's end
        assert!(
            !unsafe { wait_for_helper(handle, 100) },
            "a running process is given up on after 100 ms"
        );
        child.kill().expect("the child is killed");
        child.wait().expect("the child is reaped");
        // SAFETY: as above, and the child has ended
        assert!(
            unsafe { wait_for_helper(handle, 10_000) },
            "an ended process is waited for"
        );
    }
}
