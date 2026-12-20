/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:35:26.021958
+ Revised: 	2026/12/20 00:18:50.457371
*/

//! Windows: a "save as" dialog, then the file written where the person chose.

use std::io::Write;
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

/// Writes `bytes` to `path` through a temporary file beside it, synced and then renamed over `path`: a write that fails
/// (a full disk, say) leaves the file the person chose to replace as it was. The temporary file is removed on failure.
fn write_whole(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut temp = path.as_os_str().to_owned();
    temp.push(".part");
    let temp = PathBuf::from(temp);
    let result = write_synced(&temp, bytes).and_then(|()| std::fs::rename(&temp, path));
    if let Err(error) = &result {
        tracing::warn!(?error, "the file wasn't saved");
        match std::fs::remove_file(&temp) {
            Err(cleanup) if cleanup.kind() != std::io::ErrorKind::NotFound => {
                tracing::warn!(error = ?cleanup, "a temporary file is left behind");
            }
            _ => {}
        }
    }
    result
}

/// Creates `path` with `bytes` in it and syncs them to the disk.
fn write_synced(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut file = std::fs::File::create(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

#[cfg(test)]
mod tests {
    use super::write_whole;

    #[test]
    fn a_write_that_cannot_finish_leaves_the_file_it_replaces_whole() {
        let dir = tempfile::tempdir().expect("dir");
        let target = dir.path().join("card.png");
        std::fs::write(&target, b"the old card").expect("written");
        // the temporary file can't be created: a folder is where it would go
        std::fs::create_dir(dir.path().join("card.png.part")).expect("folder");
        assert!(write_whole(&target, b"the new card").is_err(), "the write fails");
        assert_eq!(std::fs::read(&target).expect("read"), b"the old card");
    }

    #[test]
    fn a_saved_file_replaces_the_old_one_and_leaves_no_temporary_file() {
        let dir = tempfile::tempdir().expect("dir");
        let target = dir.path().join("card.png");
        std::fs::write(&target, b"the old card").expect("written");
        write_whole(&target, b"the new card").expect("saved");
        assert_eq!(std::fs::read(&target).expect("read"), b"the new card");
        assert!(!dir.path().join("card.png.part").exists());
    }
}
