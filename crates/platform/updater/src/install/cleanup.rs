/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 15:46:43.743922
+ Revised: 	2026/12/21 08:11:48.715506
*/

//! Deleting what updates leave behind: the downloads a run quit on or finished without placing, and the program a swap
//! moved aside. A program that is still running can't be deleted on Windows: it is deleted once this process exits, or
//! at the next restart (the elevated helper's way), and [`clean_old_copies`] removes the leftovers at a later start.

use std::path::Path;

use crate::download::{PARTIAL, PREFIX, WHOLE};
use crate::lock::{Hold, try_hold};

/// The old program: deleted now if nothing runs it, else once this process exits.
pub(super) fn delete_old(old: &Path) {
    if let Err(running) = std::fs::remove_file(old) {
        tracing::info!(target: "timtapper::update", %running, "the old program goes once this one exits");
        #[cfg(windows)]
        if let Err(err) = self_replace::self_delete_at(old) {
            tracing::info!(target: "timtapper::update", %err, "the old program is deleted at the next start instead");
        }
    }
}

/// The old program, as the elevated helper leaves it: deleted now if nothing holds it, else at the next restart.
/// The app waits for the helper and exits only after it, so the program is still mapped while the helper runs.
pub(super) fn delete_old_at_restart(old: &Path) {
    if let Err(held) = std::fs::remove_file(old) {
        tracing::info!(target: "timtapper::update", %held, "the old program goes at the next restart");
        #[cfg(windows)]
        schedule_delete_at_restart(old);
    }
}

/// Asks Windows to delete `path` at the next restart (`MOVEFILE_DELAY_UNTIL_REBOOT`, which needs the administrator
/// rights the helper runs with). A failure is logged: the old program then stays until the next elevated update.
#[cfg(windows)]
#[expect(
    unsafe_code,
    reason = "MoveFileExW with no new name is Windows' only way to delete a file at the next restart"
)]
fn schedule_delete_at_restart(path: &Path) {
    use std::os::windows::ffi::OsStrExt;

    use windows_sys::Win32::Storage::FileSystem::{MOVEFILE_DELAY_UNTIL_REBOOT, MoveFileExW};
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    // SAFETY: `wide` is a NUL-terminated path that outlives the call; a null new name means "delete"
    let moved = unsafe { MoveFileExW(wide.as_ptr(), std::ptr::null(), MOVEFILE_DELAY_UNTIL_REBOOT) };
    if moved == 0 {
        let error = std::io::Error::last_os_error();
        super::notes::note(format!(
            "the old program {} couldn't be scheduled for deletion at restart: {error}",
            path.display()
        ));
    }
}

/// Deletes what earlier swaps left beside `exe` (`<exe>.old`, `<exe>.old-<pid>`, `<exe>.new`, the elevated helper's
/// `<exe>.staged`); a file this user
/// may not delete (an all-users install) is left for the next elevated update.
pub fn clean_old_copies(exe: &Path) {
    let (Some(folder), Some(name)) = (exe.parent(), exe.file_name()) else {
        return;
    };
    let name = name.to_string_lossy();
    let Some(entries) = listing(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let file = entry.file_name().to_string_lossy().into_owned();
        let leftover = file
            .strip_prefix(name.as_ref())
            .is_some_and(|rest| [".new", ".old", ".staged"].contains(&rest) || rest.starts_with(".old-"));
        if !leftover {
            continue;
        }
        match std::fs::remove_file(entry.path()) {
            Ok(()) => {}
            Err(err) if err.kind() == std::io::ErrorKind::PermissionDenied => {
                tracing::info!(
                    target: "timtapper::update",
                    file,
                    "an old copy this user may not delete stays until an elevated update or a restart removes it"
                );
            }
            Err(err) => tracing::warn!(target: "timtapper::update", %err, file, "an old copy wasn't deleted"),
        }
    }
}

/// Deletes the downloads an earlier run left in `folder`. A partial file (one still being written when its run quit)
/// is removed unless another run holds its lock, which the download takes while it writes ([`crate::download`]): the
/// lock ends with its process, so a lock that can be taken is a run that is gone (where files can't be locked, a partial
/// file goes once older than any download can be). A finished download, or its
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
fn listing(folder: &Path) -> Option<std::fs::ReadDir> {
    match std::fs::read_dir(folder) {
        Ok(entries) => Some(entries),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => None,
        Err(err) => {
            tracing::warn!(target: "timtapper::update", %err, folder = %folder.display(), "the folder can't be read, so its leftovers stay");
            None
        }
    }
}

/// Whether no running download holds the file at `path`: its lock can be taken (and is given back at once). On a
/// system without file locks (Android) a download writes unlocked, so a partial file there is stale once older than
/// any download can be.
fn unheld(path: &Path) -> bool {
    let Ok(file) = std::fs::File::open(path) else {
        return false; // gone since it was listed
    };
    match try_hold(&file) {
        Hold::Taken => true,
        Hold::Elsewhere => false,
        Hold::Unsupported => aged(path),
        Hold::Failed(err) => {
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
