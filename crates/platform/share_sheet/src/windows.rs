/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:35:26.021958
+ Revised: 	2026/12/20 02:24:03.249495
*/

//! Windows: a "save as" dialog, then the file written where the person chose.

use std::path::{Path, PathBuf};

use crate::{Delivery, ShareError, SharedFile, failed};

pub async fn save_as(file: &SharedFile<'_>) -> Result<Delivery, ShareError> {
    let ext = file.name.rsplit_once('.').map_or("", |(_, ext)| ext);
    let picked = rfd::AsyncFileDialog::new()
        .set_file_name(file.name)
        .add_filter(ext, &[ext])
        .save_file()
        .await;
    let Some(target) = picked else {
        return Ok(Delivery::Cancelled);
    };
    write_whole(target.path(), file.bytes).map_err(|e| failed(file, e))?;
    Ok(Delivery::Saved)
}

/// How many names are tried for a temporary file before giving up.
const TEMP_ATTEMPTS: u32 = 100;

/// Creates a new file beside `path`, under a name no file holds yet (`<name>.<pid>-<n>.part`): a file the person
/// already has under the plain `.part` name is never opened, overwritten or removed.
fn create_temporary(path: &Path) -> std::io::Result<(PathBuf, std::fs::File)> {
    let mut last = None;
    for attempt in 0..TEMP_ATTEMPTS {
        let mut name = path.as_os_str().to_owned();
        name.push(format!(".{}-{attempt}.part", std::process::id()));
        let temp = PathBuf::from(name);
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&temp) {
            Ok(file) => return Ok((temp, file)),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => last = Some(e),
            Err(e) => return Err(e),
        }
    }
    Err(last.unwrap_or_else(|| std::io::Error::other("no free temporary name")))
}

/// Writes `bytes` to `path` through a temporary file beside it (one this call created), synced and then renamed over
/// `path`: a write that fails (a full disk, say) leaves the file the person chose to replace as it was. The temporary
/// file is removed on failure; a file the person already had under the temporary's name is never touched.
fn write_whole(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let (temp, file) = create_temporary(path)?;
    let result = write_synced(file, bytes).and_then(|()| std::fs::rename(&temp, path));
    if result.is_err() {
        // the failure itself is logged once, by the caller that tells the person
        match std::fs::remove_file(&temp) {
            Err(cleanup) if cleanup.kind() != std::io::ErrorKind::NotFound => {
                tracing::warn!(error = ?cleanup, "a temporary file is left behind");
            }
            _ => {}
        }
    }
    result
}

/// Writes `bytes` into `file` and syncs them to the disk.
fn write_synced(mut file: std::fs::File, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    file.write_all(bytes)?;
    file.sync_all()
}

#[cfg(test)]
mod tests {
    use super::write_whole;

    /// The names in `dir`, sorted.
    fn names(dir: &std::path::Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(dir)
            .expect("read")
            .map(|entry| entry.expect("entry").file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn a_file_the_person_has_under_the_temporary_name_is_left_alone() {
        let dir = tempfile::tempdir().expect("dir");
        let target = dir.path().join("card.png");
        std::fs::write(dir.path().join("card.png.part"), b"their notes").expect("written");
        write_whole(&target, b"the new card").expect("saved");
        assert_eq!(
            std::fs::read(dir.path().join("card.png.part")).expect("read"),
            b"their notes"
        );
        assert_eq!(std::fs::read(&target).expect("read"), b"the new card");
    }

    #[test]
    fn a_write_that_cannot_finish_leaves_nothing_behind() {
        let dir = tempfile::tempdir().expect("dir");
        let target = dir.path().join("card.png");
        std::fs::write(dir.path().join("card.png.part"), b"their notes").expect("written");
        // a folder where the file goes: the rename over it is refused after the temporary file was written
        std::fs::create_dir(&target).expect("folder");
        let before = names(dir.path());
        assert!(write_whole(&target, b"the new card").is_err(), "the write fails");
        assert_eq!(
            names(dir.path()),
            before,
            "the temporary file is removed, nothing else changes"
        );
        assert_eq!(
            std::fs::read(dir.path().join("card.png.part")).expect("read"),
            b"their notes"
        );
    }

    #[test]
    fn a_saved_file_replaces_the_old_one_and_leaves_no_temporary_file() {
        let dir = tempfile::tempdir().expect("dir");
        let target = dir.path().join("card.png");
        std::fs::write(&target, b"the old card").expect("written");
        write_whole(&target, b"the new card").expect("saved");
        assert_eq!(std::fs::read(&target).expect("read"), b"the new card");
        assert_eq!(names(dir.path()), vec!["card.png".to_owned()]);
    }
}
