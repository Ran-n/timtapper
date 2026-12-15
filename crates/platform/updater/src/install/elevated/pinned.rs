/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 16:35:00.536984
+ Revised: 	2026/12/15 16:35:00.536984
*/

//! Holding a folder the helper writes in, so it can't be swapped for a junction between the check and the write (the
//! helper's report, [`super::report`]). Windows only.

use std::fs::{File, Metadata, OpenOptions};
use std::io;
use std::path::Path;

/// Whether `meta` is a reparse point: a symbolic link or a junction (which `is_symlink` doesn't always report).
pub(super) fn is_reparse_point(meta: &Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
    meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

/// Opens `folder` and holds it: a handle on the folder itself (a link or a junction is opened as itself, and refused),
/// shared for reading and writing but not for deleting, so the folder can't be renamed or deleted while the handle is
/// open. The folder then stays where it was checked, and a name created in it lands there.
///
/// # Errors
/// The folder can't be opened, or it is not a folder but a link or a junction.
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
    if meta.is_dir() && !is_reparse_point(&meta) {
        Ok(handle)
    } else {
        Err(io::Error::other(format!(
            "{} is a link or a junction, not a folder",
            folder.display()
        )))
    }
}
