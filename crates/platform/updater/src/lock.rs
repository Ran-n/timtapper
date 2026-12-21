/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 08:11:48.603454
+ Revised: 	2026/12/21 08:11:48.603454
*/

//! The lock a download holds on its partial file while it writes it, so a start-up cleanup in another process leaves
//! that file alone. Rust's standard library has no file locks on every system (Android has none), so "this system
//! can't lock" is an answer of its own: the download goes ahead unlocked, and the cleanup falls back to the file's age.

use std::fs::{File, TryLockError};
use std::io::ErrorKind;

use crate::download::DownloadError;

/// What trying a file's lock found.
#[derive(Debug)]
pub(crate) enum Hold {
    /// The lock was taken: no other process holds it.
    Taken,
    /// Another process holds it.
    Elsewhere,
    /// This system has no file locks.
    Unsupported,
    /// The attempt failed for another reason.
    Failed(std::io::Error),
}

/// Tries to take `file`'s lock without waiting; it is given back when `file` is closed.
pub(crate) fn try_hold(file: &File) -> Hold {
    verdict(file.try_lock())
}

/// What a lock attempt's result means.
pub(crate) fn verdict(result: Result<(), TryLockError>) -> Hold {
    match result {
        Ok(()) => Hold::Taken,
        Err(TryLockError::WouldBlock) => Hold::Elsewhere,
        Err(TryLockError::Error(err)) if err.kind() == ErrorKind::Unsupported => Hold::Unsupported,
        Err(TryLockError::Error(err)) => Hold::Failed(err),
    }
}

/// Whether the partial file may be written, given its lock. A system without file locks (Android) writes it unlocked:
/// the start-up cleanup there removes a partial file by its age instead.
pub(crate) fn may_write(hold: Hold) -> Result<(), DownloadError> {
    match hold {
        Hold::Taken => Ok(()),
        Hold::Unsupported => {
            tracing::info!(target: "timtapper::update", "this system has no file locks: the download is written unlocked");
            Ok(())
        }
        Hold::Elsewhere => Err(DownloadError::Disk("the file is locked by another run".into())),
        Hold::Failed(err) => Err(DownloadError::Disk(format!("the file is locked: {err}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_system_without_file_locks_is_told_apart_from_a_failure() {
        let unsupported = std::io::Error::new(ErrorKind::Unsupported, "try_lock() not supported");
        assert!(matches!(
            verdict(Err(TryLockError::Error(unsupported))),
            Hold::Unsupported
        ));
        let denied = std::io::Error::from(ErrorKind::PermissionDenied);
        assert!(matches!(verdict(Err(TryLockError::Error(denied))), Hold::Failed(_)));
        assert!(matches!(verdict(Err(TryLockError::WouldBlock)), Hold::Elsewhere));
        assert!(matches!(verdict(Ok(())), Hold::Taken));
    }

    #[test]
    fn a_lock_another_handle_holds_is_found_held_where_files_can_be_locked() {
        let dir = tempfile::tempdir().expect("dir");
        let path = dir.path().join("held");
        let first = File::create(&path).expect("created");
        if cfg!(target_os = "android") {
            // the standard library has no file locks there
            assert!(matches!(try_hold(&first), Hold::Unsupported));
            return;
        }
        assert!(matches!(try_hold(&first), Hold::Taken));
        let second = File::open(&path).expect("opened");
        assert!(matches!(try_hold(&second), Hold::Elsewhere));
    }

    #[test]
    fn a_download_is_written_unlocked_where_the_system_has_no_locks_but_not_beside_another_run() {
        assert_eq!(may_write(Hold::Taken), Ok(()));
        assert_eq!(may_write(Hold::Unsupported), Ok(()));
        assert!(matches!(may_write(Hold::Elsewhere), Err(DownloadError::Disk(_))));
        let failed = Hold::Failed(std::io::Error::from(ErrorKind::PermissionDenied));
        assert!(matches!(may_write(failed), Err(DownloadError::Disk(_))));
    }
}
