/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 16:35:00.536984
+ Revised: 	2026/12/15 20:05:52.908273
*/

//! Holding a folder the helper writes in, so it can't be swapped for a junction between the check and the write (the
//! helper's report, [`super::report`]). Windows only.

use std::fs::{File, Metadata, OpenOptions};
use std::io;
use std::path::{Component, Path, PathBuf};

/// Whether `meta` is a reparse point: a symbolic link or a junction (which `is_symlink` doesn't always report).
pub(super) fn is_reparse_point(meta: &Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
    meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

/// Opens `folder` and holds it: a handle on the folder itself (a link or a junction is opened as itself, and refused),
/// shared for reading and writing but not for deleting, so the folder can't be renamed or deleted while the handle is
/// open. The folder then stays where it was checked, and a name created in it lands there. The path to it must have
/// no link or junction at any level (see [`refuse_links_on_the_way`]).
///
/// # Errors
/// The folder can't be opened, it is not a folder but a link or a junction, or a link is on the way to it.
pub(super) fn pin_folder(folder: &Path) -> io::Result<File> {
    use std::os::windows::fs::OpenOptionsExt;
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_READ, FILE_SHARE_WRITE,
    };
    let handle = OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(folder)?;
    let meta = handle.metadata()?;
    if !meta.is_dir() || is_reparse_point(&meta) {
        return Err(io::Error::other(format!(
            "{} is a link or a junction, not a folder",
            folder.display()
        )));
    }
    refuse_links_on_the_way(folder)?;
    Ok(handle)
}

/// Refuses `folder` when any folder on its path is a link or a junction, not only the last one: the helper writes as
/// an administrator, and a junction above the download folder would send its write somewhere else. Called while the
/// folder is held: a folder can't be renamed while a file beneath it is open without delete sharing, so the path
/// checked here is the one the write goes by. A `..` is refused rather than normalised: the check then reads each
/// folder of the path as it is written, and none is skipped.
fn refuse_links_on_the_way(folder: &Path) -> io::Result<()> {
    let mut so_far = PathBuf::new();
    for part in folder.components() {
        if matches!(part, Component::ParentDir) {
            return Err(io::Error::other(format!(
                "{} has a `..` in it: give the folder's own path",
                folder.display()
            )));
        }
        so_far.push(part);
        if !matches!(part, Component::Normal(_)) {
            continue;
        }
        let meta = std::fs::symlink_metadata(&so_far)?;
        if is_reparse_point(&meta) || !meta.is_dir() {
            return Err(io::Error::other(format!(
                "{} is a link or a junction on the way to the folder",
                so_far.display()
            )));
        }
    }
    Ok(())
}

#[cfg(test)]
pub(super) mod tests;
