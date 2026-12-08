/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 23:55:35.658616
+ Revised: 	2026/12/08 16:17:33.705531
*/

//! Moving the data folder from where the Python app and early Rust builds kept it on Windows
//! (`%APPDATA%\Your Company\Timtapper\data`) to Breren's (`%APPDATA%\Breren\timtapper\data`), once, before anything
//! opens it.
//!
//! A rename when it can; otherwise (another volume, a file held open) every file is copied and checked by size and
//! BLAKE3, then the old folder deleted. Nothing is ever half-moved: a failed copy deletes the partial new folder, and
//! the caller keeps using the old one this run.

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

/// What [`migrate`] found and did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Migration {
    /// No old folder: nothing to move.
    Nothing,
    /// The old folder is now the new one. `leftovers` names what couldn't be tidied after (an old folder a copy
    /// couldn't delete, an empty parent that stayed), for the log.
    Moved {
        /// Where the data was.
        from: PathBuf,
        /// Where it is now.
        to: PathBuf,
        /// What stayed behind, and why.
        leftovers: Vec<String>,
    },
    /// Both folders exist: the new one is used and the old one left alone.
    BothExist {
        /// The old folder, untouched.
        old: PathBuf,
        /// The folder in use.
        new: PathBuf,
    },
}

/// The move failed; the old folder is whole and no new folder is left.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MigrateError {
    /// The folder that stays in use.
    pub from: PathBuf,
    /// Where it should have gone.
    pub to: PathBuf,
    /// Why it couldn't.
    pub reason: String,
}

impl fmt::Display for MigrateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} couldn't be moved to {}: {}",
            self.from.display(),
            self.to.display(),
            self.reason
        )
    }
}

impl std::error::Error for MigrateError {}

/// The file operations a move needs, so tests can make one fail.
pub trait Files {
    /// Renames `from` to `to` in one step.
    ///
    /// # Errors
    /// The system's reason.
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()>;
    /// Copies the file `from` to `to`.
    ///
    /// # Errors
    /// The system's reason.
    fn copy(&self, from: &Path, to: &Path) -> io::Result<()>;
}

/// The real file system.
pub struct RealFiles;

impl Files for RealFiles {
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        std::fs::rename(from, to)
    }

    fn copy(&self, from: &Path, to: &Path) -> io::Result<()> {
        std::fs::copy(from, to).map(drop)
    }
}

/// Moves `from` to `to` when only `from` exists (see the module doc).
///
/// # Errors
/// [`MigrateError`] when it couldn't: `from` is then whole and `to` absent.
pub fn migrate(from: &Path, to: &Path, files: &dyn Files) -> Result<Migration, MigrateError> {
    if !from.is_dir() {
        return Ok(Migration::Nothing);
    }
    if to.exists() {
        return Ok(Migration::BothExist {
            old: from.to_path_buf(),
            new: to.to_path_buf(),
        });
    }
    // what this move creates, so a failed one takes it all away (the new folder and parents such as `Breren`)
    let made = to
        .ancestors()
        .take_while(|p| !p.exists())
        .last()
        .unwrap_or(to)
        .to_path_buf();
    let leftovers = place(from, to, files).map_err(|reason| MigrateError {
        from: from.to_path_buf(),
        to: to.to_path_buf(),
        reason: undo(&made, reason),
    })?;
    Ok(Migration::Moved {
        from: from.to_path_buf(),
        to: to.to_path_buf(),
        leftovers,
    })
}

/// Puts `from` at `to`: a rename, else a checked copy and the old folder deleted; returns what stayed behind.
fn place(from: &Path, to: &Path, files: &dyn Files) -> Result<Vec<String>, String> {
    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    let mut leftovers = Vec::new();
    if files.rename(from, to).is_err() {
        copy_verified(from, to, files)?;
        if let Err(e) = std::fs::remove_dir_all(from) {
            leftovers.push(format!("{} (copied, but not deleted: {e})", from.display()));
        }
    }
    leftovers.extend(remove_empty_parents(from));
    Ok(leftovers)
}

/// Removes `made` (what a failed move created) and returns `reason`, saying so when it couldn't.
fn undo(made: &Path, reason: String) -> String {
    match std::fs::remove_dir_all(made) {
        Ok(()) => reason,
        Err(e) if e.kind() == io::ErrorKind::NotFound => reason,
        Err(e) => format!("{reason}; {} couldn't be removed: {e}", made.display()),
    }
}

/// Copies the tree `from` into the new folder `to`, checking each file's size and BLAKE3 against its source.
fn copy_verified(from: &Path, to: &Path, files: &dyn Files) -> Result<(), String> {
    std::fs::create_dir(to).map_err(|e| format!("{}: {e}", to.display()))?;
    let entries = std::fs::read_dir(from).map_err(|e| format!("{}: {e}", from.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("{}: {e}", from.display()))?;
        let (source, target) = (entry.path(), to.join(entry.file_name()));
        if entry
            .file_type()
            .map_err(|e| format!("{}: {e}", source.display()))?
            .is_dir()
        {
            copy_verified(&source, &target, files)?;
            continue;
        }
        files
            .copy(&source, &target)
            .map_err(|e| format!("{}: {e}", source.display()))?;
        if fingerprint(&source)? != fingerprint(&target)? {
            return Err(format!("{} changed in the copy", source.display()));
        }
    }
    Ok(())
}

/// A file's size and BLAKE3.
fn fingerprint(path: &Path) -> Result<(u64, blake3::Hash), String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok((bytes.len() as u64, blake3::hash(&bytes)))
}

/// The old folder's parents (`Timtapper`, `Your Company`) once empty; returns what stayed and why, except a parent
/// that still holds something (the Python app's other files), which is kept on purpose.
fn remove_empty_parents(from: &Path) -> Vec<String> {
    let mut leftovers = Vec::new();
    for parent in from.ancestors().skip(1).take(2) {
        match std::fs::remove_dir(parent) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::DirectoryNotEmpty || e.kind() == io::ErrorKind::NotFound => break,
            Err(e) => {
                leftovers.push(format!("{} (empty, but not deleted: {e})", parent.display()));
                break;
            }
        }
    }
    leftovers
}

#[cfg(test)]
mod tests;
