/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 02:05:28.895307
+ Revised: 	2026/12/15 14:46:43.984559
*/

//! Replacing the program file. The new file is copied whole beside the program first, then the program is moved
//! aside and the copy moved in; if that fails the old one goes back, so a full disk never leaves no program. A
//! running `.exe` can't be deleted on Windows, so the one moved aside is deleted once this process exits (or at the
//! next start, [`clean_old_copies`]).

use std::path::{Path, PathBuf};

use super::InstallError;
use crate::signature::hashes;

/// Puts a verified download where the program is (a port: tests replace a scratch file, never the test binary).
pub trait Replacer {
    /// Replaces `exe` with a copy of `download`, but only a copy whose BLAKE3 is `blake3` (either case): the copy is
    /// hashed where it is written, and that copy is what goes in, so a download changed after its check can't be
    /// swapped in.
    ///
    /// # Errors
    /// [`InstallError`] saying why; `exe` is then as it was.
    fn replace(&self, download: &Path, exe: &Path, blake3: &str) -> Result<(), InstallError>;
}

/// The real swap, run by the app as the person's own program: the program moved aside is deleted at once, else when
/// this process exits.
pub struct SwapExe;

/// The swap run by the elevated helper: the program moved aside is deleted at once, else Windows deletes it at the
/// next restart. The helper can do that (it runs as an administrator), and the app's own start can't delete a file
/// the administrator owns.
pub struct SwapExeElevated;

fn beside(exe: &Path, suffix: &str) -> PathBuf {
    let mut name = exe.file_name().unwrap_or_default().to_owned();
    name.push(suffix);
    exe.with_file_name(name)
}

fn fail(what: &str, path: &Path, error: &std::io::Error) -> InstallError {
    InstallError(format!("{what} {}: {error}", path.display()))
}

impl Replacer for SwapExe {
    fn replace(&self, download: &Path, exe: &Path, blake3: &str) -> Result<(), InstallError> {
        swap(download, exe, blake3, &delete_old)
    }
}

impl Replacer for SwapExeElevated {
    fn replace(&self, download: &Path, exe: &Path, blake3: &str) -> Result<(), InstallError> {
        swap(download, exe, blake3, &delete_old_at_restart)
    }
}

/// Copies `download` beside `exe` (checking the copy), moves `exe` aside and puts the copy in its place; `retire` gets
/// the moved-aside program once the new one is in place.
fn swap(download: &Path, exe: &Path, blake3: &str, retire: &dyn Fn(&Path)) -> Result<(), InstallError> {
    let new = beside(exe, ".new");
    let old = beside(exe, ".old");
    if let Err(err) = copy_checked(download, &new, blake3) {
        discard(&new); // a part-written or changed copy
        return Err(err);
    }
    if let Err(err) = make_executable(&new).and_then(|()| clear_old(exe, &old)) {
        discard(&new);
        return Err(err);
    }
    if let Err(e) = std::fs::rename(exe, &old) {
        discard(&new);
        return Err(fail("couldn't move aside", exe, &e));
    }
    if let Err(e) = std::fs::rename(&new, exe) {
        let restored = std::fs::rename(&old, exe);
        discard(&new);
        return Err(match restored {
            Ok(()) => fail("couldn't put the update at", exe, &e),
            Err(back) => fail("couldn't put back (after a failed update)", exe, &back),
        });
    }
    retire(&old);
    Ok(())
}

/// Copies `download` to `new` and checks the copy's bytes, the ones that will be installed: their BLAKE3 must be
/// `blake3`. Hashing the download and copying it again later would leave a gap in which it could change.
fn copy_checked(download: &Path, new: &Path, blake3: &str) -> Result<(), InstallError> {
    std::fs::copy(download, new).map_err(|e| fail("couldn't copy the update to", new, &e))?;
    let bytes = std::fs::read(new).map_err(|e| fail("couldn't read the copy at", new, &e))?;
    if hashes::of(&bytes).blake3 != blake3.to_ascii_lowercase() {
        return Err(InstallError("the update changed after it was checked".into()));
    }
    Ok(())
}

/// Makes room for the program to be moved aside: an older swap's copy still running or locked goes elsewhere.
fn clear_old(exe: &Path, old: &Path) -> Result<(), InstallError> {
    if old.exists() && std::fs::remove_file(old).is_err() {
        std::fs::rename(old, beside(exe, &format!(".old-{}", std::process::id())))
            .map_err(|e| fail("couldn't move aside", old, &e))?;
    }
    Ok(())
}

/// Deletes the new copy after a failed swap. The swap's own failure is the one reported; a copy that won't go is
/// logged and left for the next start's [`clean_old_copies`].
fn discard(new: &Path) {
    match std::fs::remove_file(new) {
        Ok(()) => {}
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {} // the copy never started
        Err(err) => {
            tracing::warn!(target: "timtapper::update", %err, file = %new.display(), "the new copy wasn't deleted");
        }
    }
}

#[cfg(unix)]
fn make_executable(path: &Path) -> Result<(), InstallError> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755))
        .map_err(|e| fail("couldn't make executable", path, &e))
}

#[cfg(not(unix))]
#[expect(clippy::unnecessary_wraps, reason = "one signature on every platform")]
fn make_executable(_: &Path) -> Result<(), InstallError> {
    Ok(())
}

/// The old program: deleted now if nothing runs it, else once this process exits.
fn delete_old(old: &Path) {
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
fn delete_old_at_restart(old: &Path) {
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
        tracing::error!(
            target: "timtapper::update",
            %error,
            file = %path.display(),
            "the old program couldn't be scheduled for deletion at restart"
        );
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
    let Some(entries) = super::listing(folder) else {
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

/// Whether replacing the program in `folder` needs administrator rights: only "access denied" when creating a file
/// there says so (any other failure is reported as it is, so a test never brings up a prompt).
///
/// # Errors
/// [`InstallError`] for any other failure.
pub fn needs_elevation(folder: &Path) -> Result<bool, InstallError> {
    let probe = folder.join(format!(".timtapper-update-probe-{}", std::process::id()));
    match std::fs::File::create(&probe) {
        Ok(file) => {
            drop(file);
            if let Err(err) = std::fs::remove_file(&probe) {
                tracing::warn!(target: "timtapper::update", %err, file = %probe.display(), "the write probe wasn't deleted");
            }
            Ok(false)
        }
        Err(err) if err.kind() == std::io::ErrorKind::PermissionDenied => Ok(true),
        Err(err) => Err(fail("couldn't write in", folder, &err)),
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::path::{Path, PathBuf};

    use super::{delete_old_at_restart, swap};
    use crate::signature::hashes;

    #[test]
    fn the_program_moved_aside_is_handed_to_retire_once_the_copy_is_in_place() {
        let dir = tempfile::tempdir().expect("a folder");
        let exe = dir.path().join("timtapper.exe");
        let download = dir.path().join("download.exe");
        std::fs::write(&exe, b"old").expect("written");
        std::fs::write(&download, b"new").expect("written");
        let retired = RefCell::new(Vec::<PathBuf>::new());
        swap(&download, &exe, &hashes::of(b"new").blake3, &|old: &Path| {
            retired.borrow_mut().push(old.to_path_buf());
        })
        .expect("swapped");
        assert_eq!(std::fs::read(&exe).expect("read"), b"new");
        assert_eq!(*retired.borrow(), vec![dir.path().join("timtapper.exe.old")]);
    }

    #[test]
    fn a_failed_swap_leaves_the_program_and_retires_nothing() {
        let dir = tempfile::tempdir().expect("a folder");
        let exe = dir.path().join("timtapper.exe");
        std::fs::write(&exe, b"old").expect("written");
        let retired = RefCell::new(0);
        let result = swap(
            &dir.path().join("missing"),
            &exe,
            &hashes::of(b"new").blake3,
            &|_: &Path| {
                *retired.borrow_mut() += 1;
            },
        );
        assert!(result.is_err());
        assert_eq!(std::fs::read(&exe).expect("read"), b"old");
        assert_eq!(*retired.borrow(), 0);
    }

    #[test]
    fn an_old_program_nothing_holds_is_deleted_at_once() {
        let dir = tempfile::tempdir().expect("a folder");
        let old = dir.path().join("timtapper.exe.old");
        std::fs::write(&old, b"old").expect("written");
        delete_old_at_restart(&old);
        assert!(!old.exists());
    }
}
