/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 15:46:43.072386
+ Revised: 	2026/12/15 16:34:33.900320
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

/// The helper's report, if it left one, logged in the app's own log and deleted. Returns whether there was one.
pub(super) fn log_report(download: &Path) -> bool {
    let report = report_path(download);
    match std::fs::read_to_string(&report) {
        Ok(text) => {
            tracing::warn!(target: "timtapper::update", helper = %text.trim(), "the elevated helper reported");
            if let Err(err) = std::fs::remove_file(&report) {
                tracing::warn!(target: "timtapper::update", %err, "the helper's report wasn't deleted");
            }
            true
        }
        Err(err) if err.kind() == io::ErrorKind::NotFound => false,
        Err(err) => {
            tracing::warn!(target: "timtapper::update", %err, "the helper's report couldn't be read");
            true
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{PREFIX, pin_folder, report_path, report_path_for, write_report};

    fn args_naming(download: &Path) -> Vec<String> {
        vec![
            "exe".into(),
            download.display().to_string(),
            "hash".into(),
            "1.0.0".into(),
            "file".into(),
        ]
    }

    /// A junction at `link` to `target`, made as `mklink /J` makes one (no administrator rights needed).
    fn junction(link: &Path, target: &Path) {
        let made = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(link)
            .arg(target)
            .status()
            .expect("cmd runs");
        assert!(made.success(), "mklink /J made the junction");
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
