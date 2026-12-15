/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 02:05:28.736922
+ Revised: 	2026/12/15 13:58:25.257274
*/

//! Putting a verified download in place: on the desktop the running program is replaced (a [`Replacer`], so tests
//! swap a scratch file instead of the test binary) and started again; on Android the APK goes to the system's
//! package installer. Also the download folder and the start-up cleanup of what earlier updates left.

#[cfg(target_os = "android")]
mod android;
#[cfg(windows)]
mod elevated;
#[cfg(windows)]
mod helper_wait;
mod swap;

use std::path::{Path, PathBuf};

#[cfg(target_os = "android")]
pub use android::hand_to_installer;
/// The reason given when the elevated helper outlasts its wait: it may still finish on its own, so the download is kept.
pub const HELPER_TOO_SLOW: &str =
    "the update with administrator rights took too long, and may still finish on its own: restart timtapper later";
#[cfg(windows)]
pub use elevated::{HELPER_ARG, HelperOutcome, Request, Trust, elevate, replace_checked, run_helper};
pub use swap::{Replacer, SwapExe, SwapExeElevated, clean_old_copies, needs_elevation};

/// Puts the download at `download` in place of `exe` with `replacer`, but only if the file still has the BLAKE3 it was
/// verified to have: a download changed since the check is never swapped in. The elevated helper checks the same.
///
/// # Errors
/// [`InstallError`] when the file can't be read or has changed (`exe` is then as it was), or when `replacer` fails.
pub fn replace_verified<R: Replacer>(
    replacer: &R,
    download: &Path,
    blake3: &str,
    exe: &Path,
) -> Result<(), InstallError> {
    let bytes = std::fs::read(download).map_err(|e| InstallError(format!("couldn't read the update again: {e}")))?;
    if hashes::of(&bytes).blake3 != blake3.to_ascii_lowercase() {
        return Err(InstallError("the update changed after it was checked".into()));
    }
    replacer.replace(download, exe)
}

use crate::download::{PARTIAL, PREFIX, WHOLE};
use crate::signature::hashes;

/// Why the program couldn't be replaced.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct InstallError(pub String);

/// Where downloads go: `<cache>/updates`, or a debug build's `TIMTAPPER_UPDATE_DIR` (tests never write the real one).
///
/// # Errors
/// [`InstallError`] when the system names no cache folder.
pub fn download_folder() -> Result<PathBuf, InstallError> {
    #[cfg(debug_assertions)]
    if let Ok(folder) = std::env::var("TIMTAPPER_UPDATE_DIR") {
        return Ok(PathBuf::from(folder));
    }
    cache_folder().map(|c| c.join("updates"))
}

#[cfg(target_os = "android")]
fn cache_folder() -> Result<PathBuf, InstallError> {
    android::cache_dir()
}

#[cfg(not(target_os = "android"))]
fn cache_folder() -> Result<PathBuf, InstallError> {
    let local = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("XDG_CACHE_HOME"))
        .ok_or_else(|| InstallError("the system names no cache folder".into()))?;
    Ok(PathBuf::from(local).join("Timtapper"))
}

/// Deletes the downloads an earlier run left in `folder`. A partial file (one still being written when its run quit)
/// is removed unless another run holds its lock, which the download takes while it writes ([`crate::download`]): the
/// lock ends with its process, so a lock that can be taken is a run that is gone. A finished download, or its
/// signature, may still await its installer or the elevated helper, so it is removed only once older than any
/// download can be. Other files stay.
pub fn clean_leftovers(folder: &Path) {
    let Some(entries) = listing(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.starts_with(PREFIX) {
            continue;
        }
        let stale = if name.ends_with(PARTIAL) {
            unheld(&path)
        } else {
            aged(&path)
        };
        if stale {
            remove_leftover(&path);
        }
    }
}

/// The entries of `folder`, or none when it can't be read. A missing folder has nothing to clean; any other failure is
/// logged, and what it would have cleaned stays.
pub(crate) fn listing(folder: &Path) -> Option<std::fs::ReadDir> {
    match std::fs::read_dir(folder) {
        Ok(entries) => Some(entries),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => None,
        Err(err) => {
            tracing::warn!(target: "timtapper::update", %err, folder = %folder.display(), "the folder can't be read, so its leftovers stay");
            None
        }
    }
}

/// Whether no running download holds the file at `path`: its lock can be taken (and is given back at once).
fn unheld(path: &Path) -> bool {
    let Ok(file) = std::fs::File::open(path) else {
        return false; // gone since it was listed
    };
    match file.try_lock() {
        Ok(()) => true,
        Err(std::fs::TryLockError::WouldBlock) => false,
        Err(std::fs::TryLockError::Error(err)) => {
            tracing::warn!(target: "timtapper::update", %err, path = %path.display(), "a leftover's lock can't be tested");
            false
        }
    }
}

/// Whether the file at `path` is older than a download can be (the download limit plus ten minutes).
fn aged(path: &Path) -> bool {
    use std::time::Duration;
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.elapsed().ok())
        .is_some_and(|age| age > WHOLE + Duration::from_mins(10))
}

/// Deletes one leftover; any failure is logged, and a file already gone is fine.
fn remove_leftover(path: &Path) {
    match std::fs::remove_file(path) {
        Ok(()) => {}
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
        Err(err) => {
            tracing::warn!(target: "timtapper::update", %err, path = %path.display(), "a leftover wasn't deleted");
        }
    }
}

/// Starts `exe` again with `args`, detached from this process (no shared console or input), for the restart.
///
/// # Errors
/// [`InstallError`] when it couldn't be started.
pub fn relaunch(exe: &Path, args: &[String]) -> Result<(), InstallError> {
    let mut command = std::process::Command::new(exe);
    command
        .args(args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        command.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    }
    command
        .spawn()
        .map(drop)
        .map_err(|e| InstallError(format!("{} couldn't be started: {e}", exe.display())))
}

/// `args` as one Windows command line, each quoted as the C runtime reads it back (for `ShellExecuteExW`).
#[must_use]
pub fn command_line(args: &[String]) -> String {
    args.iter()
        .map(|arg| {
            let mut quoted = String::from('"');
            let mut backslashes = 0;
            for c in arg.chars() {
                match c {
                    '\\' => backslashes += 1,
                    '"' => {
                        quoted.push_str(&"\\".repeat(backslashes * 2 + 1));
                        quoted.push('"');
                        backslashes = 0;
                    }
                    _ => {
                        quoted.push_str(&"\\".repeat(backslashes));
                        quoted.push(c);
                        backslashes = 0;
                    }
                }
            }
            quoted.push_str(&"\\".repeat(backslashes * 2));
            quoted.push('"');
            quoted
        })
        .collect::<Vec<_>>()
        .join(" ")
}
