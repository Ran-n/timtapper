/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 02:05:28.895307
+ Revised: 	2026/12/14 20:47:51.948646
*/

//! Replacing the program file. The new file is copied whole beside the program first, then the program is moved
//! aside and the copy moved in; if that fails the old one goes back, so a full disk never leaves no program. A
//! running `.exe` can't be deleted on Windows, so the one moved aside is deleted once this process exits (or at the
//! next start, [`clean_old_copies`]).

use std::path::{Path, PathBuf};

use super::InstallError;

/// Puts a verified download where the program is (a port: tests replace a scratch file, never the test binary).
pub trait Replacer {
    /// Replaces `exe` with the file at `download`.
    ///
    /// # Errors
    /// [`InstallError`] saying why; `exe` is then as it was.
    fn replace(&self, download: &Path, exe: &Path) -> Result<(), InstallError>;
}

/// The real swap.
pub struct SwapExe;

fn beside(exe: &Path, suffix: &str) -> PathBuf {
    let mut name = exe.file_name().unwrap_or_default().to_owned();
    name.push(suffix);
    exe.with_file_name(name)
}

fn fail(what: &str, path: &Path, error: &std::io::Error) -> InstallError {
    InstallError(format!("{what} {}: {error}", path.display()))
}

impl Replacer for SwapExe {
    fn replace(&self, download: &Path, exe: &Path) -> Result<(), InstallError> {
        let new = beside(exe, ".new");
        let old = beside(exe, ".old");
        if let Err(e) = std::fs::copy(download, &new) {
            discard(&new); // a part-written copy
            return Err(fail("couldn't copy the update to", &new, &e));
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
        delete_old(&old);
        Ok(())
    }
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

/// Deletes what earlier swaps left beside `exe` (`<exe>.old`, `<exe>.old-<pid>`, `<exe>.new`, the elevated helper's
/// `<exe>.staged`); a file this user
/// may not delete (an all-users install) is left for the next elevated update.
pub fn clean_old_copies(exe: &Path) {
    let (Some(folder), Some(name)) = (exe.parent(), exe.file_name()) else {
        return;
    };
    let name = name.to_string_lossy();
    let Ok(entries) = std::fs::read_dir(folder) else {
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
                tracing::info!(target: "timtapper::update", file, "an old copy stays until the next elevated update");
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
