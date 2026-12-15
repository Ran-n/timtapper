/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 15:46:43.072386
+ Revised: 	2026/12/16 00:34:30.941913
*/

//! The elevated helper's failure report: written beside the download the app made, where the app reads it into its
//! own log. The helper runs as an administrator, so it writes only a new file there: an entry already at that name (a
//! file, a link, a junction) is never written through, and a download in a folder that is a link or a junction is
//! refused. The folder is checked through a handle that is held until the report is written (see [`pin_folder`]), so
//! nobody can swap the folder for a junction between the check and the write.

use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::download::PREFIX;

use super::pinned::{is_reparse_point, pin_folder};

/// Reports why the helper failed: beside the download, when its arguments name one the app made; otherwise only to
/// the helper's error output, which is the console of a run by hand.
pub(super) fn report_failure(args: &[String], text: &str) {
    if let Some(report) = report_path_for(args) {
        write_report(&report, text);
    } else {
        tracing::error!(target: "timtapper::update", text, "no download the app made: no report is written");
    }
}

/// Where the helper's report goes: `<download>.helper.txt`, but only for a download the app made (its name starts with
/// [`PREFIX`]) that is a plain file. The helper runs as an administrator, so it writes nothing wherever its arguments
/// point.
fn report_path_for(args: &[String]) -> Option<PathBuf> {
    let download = Path::new(args.get(1)?);
    let made_by_app = download
        .file_name()
        .is_some_and(|name| name.to_string_lossy().starts_with(PREFIX));
    (made_by_app && is_plain_file(download)).then(|| report_path(download))
}

/// `<download>.helper.txt`: the report beside the download.
pub(super) fn report_path(download: &Path) -> PathBuf {
    let mut name = download.as_os_str().to_owned();
    name.push(".helper.txt");
    PathBuf::from(name)
}

/// Whether `path` is a file, as itself: a link or a junction that names one is not.
fn is_plain_file(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|meta| meta.is_file() && !is_reparse_point(&meta))
}

/// Writes the report `report` with `text`. Its folder is pinned while the report is created and written. Failures are
/// logged (to the helper's error output); the helper's exit code still says the update failed.
pub(super) fn write_report(report: &Path, text: &str) {
    tracing::error!(target: "timtapper::update", text);
    if let Err(err) = write_in_pinned_folder(report, text) {
        tracing::error!(target: "timtapper::update", %err, "the helper's report wasn't written");
    }
}

fn write_in_pinned_folder(report: &Path, text: &str) -> io::Result<()> {
    let folder = report
        .parent()
        .ok_or_else(|| io::Error::other("the report has no folder"))?;
    // held until the end of this function: the name created below is in the folder that was checked
    let _pinned = pin_folder(folder)?;
    let mut file = create_report(report)?;
    file.write_all(text.as_bytes())
}

/// Creates `report` as a new file. Whatever is already at that name makes the create fail, and nothing is written
/// through it: `create_new` never follows a link, and on Windows the reparse-point flag keeps it from opening one.
fn create_report(report: &Path) -> io::Result<File> {
    use std::os::windows::fs::OpenOptionsExt;
    use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT;
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(report)
}

/// The helper's report, if it left one, logged in the app's own log and deleted whether or not it could be read, so
/// it never blocks the next one. Returns whether there was one.
pub(super) fn log_report(download: &Path) -> bool {
    let report = report_path(download);
    let bytes = match std::fs::read(&report) {
        Ok(bytes) => bytes,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return false,
        Err(err) => {
            tracing::warn!(target: "timtapper::update", %err, "the helper's report couldn't be read");
            Vec::new()
        }
    };
    if !bytes.is_empty() {
        let text = String::from_utf8_lossy(&bytes);
        tracing::warn!(target: "timtapper::update", helper = %text.trim(), "the elevated helper reported");
    }
    if let Err(err) = std::fs::remove_file(&report) {
        tracing::warn!(target: "timtapper::update", %err, "the helper's report wasn't deleted");
    }
    true
}

/// Removes a report a run left behind, before the next helper starts: the app's own file in a folder only it writes
/// (the helper runs as an administrator and only creates a new one), so a stale one must not block this run's report.
/// A failure is logged; the helper then reports as it can.
pub(super) fn clear_stale_report(download: &Path) {
    match std::fs::remove_file(report_path(download)) {
        Ok(()) => tracing::warn!(target: "timtapper::update", "a stale helper report was removed"),
        Err(err) if err.kind() == io::ErrorKind::NotFound => {}
        Err(err) => tracing::warn!(target: "timtapper::update", %err, "a stale helper report wasn't removed"),
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::super::pinned::tests::junction;
    use super::{PREFIX, clear_stale_report, log_report, pin_folder, report_path, report_path_for, write_report};

    fn args_naming(download: &Path) -> Vec<String> {
        vec![
            "exe".into(),
            download.display().to_string(),
            "hash".into(),
            "1.0.0".into(),
            "file".into(),
        ]
    }

    #[test]
    fn the_helper_reports_only_for_an_existing_download_the_app_made() {
        let dir = tempfile::tempdir().expect("folder");
        let made = dir.path().join(format!("{PREFIX}42-1"));
        std::fs::write(&made, b"download").expect("written");
        assert_eq!(
            report_path_for(&args_naming(&made)),
            Some(dir.path().join(format!("{PREFIX}42-1.helper.txt")))
        );
        let other = dir.path().join("notes.txt");
        std::fs::write(&other, b"not ours").expect("written");
        assert_eq!(
            report_path_for(&args_naming(&other)),
            None,
            "a file the app didn't make"
        );
        let missing = dir.path().join(format!("{PREFIX}gone"));
        assert_eq!(report_path_for(&args_naming(&missing)), None, "no download there");
        assert_eq!(report_path_for(&[]), None, "no download named");
    }

    #[test]
    fn a_folder_named_like_a_download_is_no_download() {
        let dir = tempfile::tempdir().expect("folder");
        let protected = dir.path().join("protected.txt");
        std::fs::write(&protected, b"keep").expect("written");
        let linked = dir.path().join(format!("{PREFIX}linked"));
        std::fs::hard_link(&protected, &linked).expect("hard link");
        // a hard link is a plain file to the file system, so the name check and the file check both still pass here
        assert!(report_path_for(&args_naming(&linked)).is_some());
        let folder = dir.path().join(format!("{PREFIX}folder"));
        std::fs::create_dir(&folder).expect("folder");
        assert_eq!(
            report_path_for(&args_naming(&folder)),
            None,
            "a folder isn't a download"
        );
    }

    #[test]
    fn a_report_never_writes_through_an_entry_already_at_its_name() {
        let dir = tempfile::tempdir().expect("folder");
        let protected = dir.path().join("protected.txt");
        std::fs::write(&protected, b"keep me").expect("written");
        let download = dir.path().join(format!("{PREFIX}42-1"));
        std::fs::write(&download, b"download").expect("written");
        let report = report_path(&download);
        std::fs::hard_link(&protected, &report).expect("a hard link where the report goes");
        write_report(&report, "the helper's failure");
        assert_eq!(
            std::fs::read(&protected).expect("read"),
            b"keep me",
            "the linked file is untouched"
        );
    }

    #[test]
    fn a_report_that_is_not_utf8_is_still_logged_and_deleted_so_the_next_one_is_written() {
        let dir = tempfile::tempdir().expect("folder");
        let download = dir.path().join(format!("{PREFIX}42-2"));
        std::fs::write(&download, b"download").expect("written");
        std::fs::write(report_path(&download), [0xff, 0xfe, b'x']).expect("written");
        assert!(log_report(&download), "a report was there");
        assert!(!report_path(&download).exists(), "deleted after reading");
        write_report(&report_path(&download), "the next failure");
        assert_eq!(
            std::fs::read(report_path(&download)).expect("read"),
            b"the next failure",
            "the next report is written, not refused"
        );
    }

    #[test]
    fn a_stale_report_is_removed_before_the_next_helper_run() {
        let dir = tempfile::tempdir().expect("folder");
        let download = dir.path().join(format!("{PREFIX}42-3"));
        std::fs::write(&download, b"download").expect("written");
        std::fs::write(report_path(&download), b"left by an earlier run").expect("written");
        clear_stale_report(&download);
        assert!(!report_path(&download).exists(), "the stale report is gone");
        write_report(&report_path(&download), "this run's failure");
        assert_eq!(
            std::fs::read(report_path(&download)).expect("read"),
            b"this run's failure"
        );
        clear_stale_report(&download);
        clear_stale_report(&download);
        assert!(!log_report(&download), "nothing left to log once cleared");
    }

    #[test]
    fn a_report_is_written_as_a_new_file_when_nothing_is_there() {
        let dir = tempfile::tempdir().expect("folder");
        let report = dir.path().join("timtapper-update-9.helper.txt");
        write_report(&report, "the helper's failure");
        assert_eq!(std::fs::read(&report).expect("read"), b"the helper's failure");
    }

    #[test]
    fn a_report_over_an_existing_file_leaves_it_untouched() {
        let dir = tempfile::tempdir().expect("folder");
        let report = dir.path().join("timtapper-update-9.helper.txt");
        std::fs::write(&report, b"an earlier report").expect("written");
        write_report(&report, "the helper's failure");
        assert_eq!(std::fs::read(&report).expect("read"), b"an earlier report");
    }

    #[test]
    fn a_folder_that_is_a_junction_is_refused_and_nothing_is_written_through_it() {
        let dir = tempfile::tempdir().expect("folder");
        let real = dir.path().join("real");
        std::fs::create_dir(&real).expect("folder");
        let link = dir.path().join("link");
        junction(&link, &real);
        assert!(pin_folder(&link).is_err(), "a junction is not a folder to write in");
        write_report(&link.join("timtapper-update-9.helper.txt"), "the helper's failure");
        assert!(
            !real.join("timtapper-update-9.helper.txt").exists(),
            "the junction's target gets nothing"
        );
    }

    #[test]
    fn a_held_folder_cannot_be_moved_away_so_the_report_lands_where_it_was_checked() {
        let dir = tempfile::tempdir().expect("folder");
        let folder = dir.path().join("downloads");
        std::fs::create_dir(&folder).expect("folder");
        let moved = dir.path().join("moved");
        let pinned = pin_folder(&folder).expect("pinned");
        assert!(
            std::fs::rename(&folder, &moved).is_err(),
            "a folder with a pinning handle can't be renamed"
        );
        drop(pinned);
        std::fs::rename(&folder, &moved).expect("moves once released");
    }
}
