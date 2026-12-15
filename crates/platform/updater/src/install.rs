/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 02:05:28.736922
+ Revised: 	2026/12/15 16:34:37.015497
*/

//! Putting a verified download in place: on the desktop the running program is replaced (a [`Replacer`], so tests
//! swap a scratch file instead of the test binary) and started again; on Android the APK goes to the system's
//! package installer. Also the download folder and the start-up cleanup of what earlier updates left.

#[cfg(target_os = "android")]
mod android;
mod cleanup;
#[cfg(windows)]
mod elevated;
#[cfg(windows)]
mod helper_wait;
mod notes;
mod swap;

use std::path::{Path, PathBuf};

#[cfg(target_os = "android")]
pub use android::hand_to_installer;
/// The reason given when the elevated helper outlasts its wait: it may still finish on its own, so the download is kept.
pub const HELPER_TOO_SLOW: &str =
    "the update with administrator rights took too long, and may still finish on its own: restart timtapper later";
pub use cleanup::{clean_leftovers, clean_old_copies};
#[cfg(windows)]
pub use elevated::{HELPER_ARG, HelperOutcome, Request, Trust, elevate, replace_checked, run_helper};
pub use swap::{Replacer, SwapExe, SwapExeElevated, needs_elevation};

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
    replacer.replace(download, exe, blake3)
}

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
