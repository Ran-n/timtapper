/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 02:05:28.895307
+ Revised: 	2026/12/15 18:55:25.010514
*/

//! Replacing the program file. The new file is copied whole beside the program first (and checked), so a full disk or
//! a failed copy fails before the program is touched. Then the program is moved aside and the copy moved in; if the
//! second move fails the old one goes back (if that fails too, the error says so and the program is then missing from
//! its place until it is put back by hand). That is the limit of what Windows allows: a running `.exe` can't be
//! replaced in place, only renamed, so the two renames are the one step that can't be made atomic. A power cut or a
//! killed process between them leaves no `<exe>` but whole copies beside it: `<exe>.old` is the old program and
//! `<exe>.new` the new one (`docs/development.md`, "The updater", says how to recover). A running `.exe` can't be
//! deleted on Windows either, so the one moved aside is deleted once this process exits (or at the next start,
//! [`clean_old_copies`](super::clean_old_copies)).

use std::path::{Path, PathBuf};

use super::InstallError;
use super::cleanup::{delete_old, delete_old_at_restart};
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

/// Copies `download` to `new`, flushes the copy to disk, and checks the copy's bytes, the ones that will be installed:
/// their BLAKE3 must be `blake3`. Hashing the download and copying it again later would leave a gap in which it could
/// change. The copy is synced before it is moved aside, so a power cut after the swap can't leave a program whose
/// bytes never reached the disk.
fn copy_checked(download: &Path, new: &Path, blake3: &str) -> Result<(), InstallError> {
    copy_synced(download, new)?;
    let bytes = std::fs::read(new).map_err(|e| fail("couldn't read the copy at", new, &e))?;
    if hashes::of(&bytes).blake3 != blake3.to_ascii_lowercase() {
        return Err(InstallError("the update changed after it was checked".into()));
    }
    Ok(())
}

/// Writes a copy of `download` at `new` (replacing any leftover) and syncs it to disk. The sync needs a handle open for
/// writing (on Windows `FlushFileBuffers` refuses a read-only one), so the copy is made through one.
fn copy_synced(download: &Path, new: &Path) -> Result<(), InstallError> {
    let mut source = std::fs::File::open(download).map_err(|e| fail("couldn't copy the update to", new, &e))?;
    let mut target = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(new)
        .map_err(|e| fail("couldn't copy the update to", new, &e))?;
    std::io::copy(&mut source, &mut target).map_err(|e| fail("couldn't copy the update to", new, &e))?;
    target
        .sync_all()
        .map_err(|e| fail("couldn't save the copy at", new, &e))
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
/// noted (for the helper's report) and left for the next start's [`clean_old_copies`](super::clean_old_copies).
fn discard(new: &Path) {
    match std::fs::remove_file(new) {
        Ok(()) => {}
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {} // the copy never started
        Err(err) => super::notes::note(format!("the new copy {} wasn't deleted: {err}", new.display())),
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

    use super::{copy_checked, swap};
    use crate::install::cleanup::delete_old_at_restart;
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
    fn a_copy_is_written_whole_over_a_stale_one_and_checked() {
        let dir = tempfile::tempdir().expect("a folder");
        let download = dir.path().join("download.exe");
        let new = dir.path().join("timtapper.exe.new");
        std::fs::write(&download, b"new bytes").expect("written");
        std::fs::write(&new, b"a longer leftover from an earlier swap").expect("written");
        copy_checked(&download, &new, &hashes::of(b"new bytes").blake3).expect("copied and checked");
        assert_eq!(
            std::fs::read(&new).expect("read"),
            b"new bytes",
            "nothing of the leftover is left"
        );
    }

    #[test]
    fn a_copy_whose_bytes_are_not_the_checked_ones_is_refused() {
        let dir = tempfile::tempdir().expect("a folder");
        let download = dir.path().join("download.exe");
        let new = dir.path().join("timtapper.exe.new");
        std::fs::write(&download, b"changed").expect("written");
        assert!(copy_checked(&download, &new, &hashes::of(b"checked").blake3).is_err());
    }

    #[test]
    fn a_missing_download_makes_no_copy() {
        let dir = tempfile::tempdir().expect("a folder");
        let new = dir.path().join("timtapper.exe.new");
        assert!(copy_checked(&dir.path().join("absent"), &new, &hashes::of(b"x").blake3).is_err());
        assert!(!new.exists());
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
