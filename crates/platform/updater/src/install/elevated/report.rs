/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 15:46:43.072386
+ Revised: 	2026/12/15 15:46:43.072386
*/

//! The elevated helper's failure report: written beside the download the app made, where the app reads it into its
//! own log. The helper runs as an administrator, so it writes only a new file there: an entry already at that name (a
//! file, a link, a junction) is never written through, and a download reached through a link or a junction is refused.

use std::fs::{File, Metadata, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::download::PREFIX;

/// Logs why the helper failed and, when its arguments name a download the app made, writes it beside the download.
pub(super) fn report_failure(args: &[String], text: &str) {
    if let Some(report) = report_path_for(args) {
        write_report(&report, text);
    } else {
        tracing::error!(target: "timtapper::update", text);
    }
}

/// Where the helper's report goes: `<download>.helper.txt`, but only for a download the app made (its name starts with
/// [`PREFIX`]) that is a plain file in a plain folder. The helper runs as an administrator, so it writes nothing
/// wherever its arguments point.
fn report_path_for(args: &[String]) -> Option<PathBuf> {
    let download = Path::new(args.get(1)?);
    let made_by_app = download
        .file_name()
        .is_some_and(|name| name.to_string_lossy().starts_with(PREFIX));
    let plain = download.parent().is_some_and(is_plain_folder) && is_plain_file(download);
    (made_by_app && plain).then(|| report_path(download))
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

/// Whether `path` is a folder, as itself: a link or a junction that names one is not.
fn is_plain_folder(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|meta| meta.is_dir() && !is_reparse_point(&meta))
}

/// Whether `meta` is a reparse point: a symbolic link or a junction (which `is_symlink` doesn't always report).
fn is_reparse_point(meta: &Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
    meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

pub(super) fn write_report(report: &Path, text: &str) {
    tracing::error!(target: "timtapper::update", text);
    // the exit code still says it failed when even this can't be written
    let written = create_report(report).and_then(|mut file| file.write_all(text.as_bytes()));
    if let Err(err) = written {
        tracing::error!(target: "timtapper::update", %err, "the helper's report wasn't written");
    }
}

/// Creates `report` as a new file. Whatever is already at that name makes the create fail, and nothing is written
/// through it: `create_new` never follows a link, and on Windows the reparse-point flag keeps it from opening one.
fn create_report(report: &Path) -> std::io::Result<File> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT;
        options.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    }
    options.open(report)
}

/// The helper's report, if it wrote one, logged in the app's own log and deleted.
pub(super) fn log_report(download: &Path) {
    let report = report_path(download);
    match std::fs::read_to_string(&report) {
        Ok(text) => {
            tracing::warn!(target: "timtapper::update", helper = %text.trim(), "the elevated helper reported");
            if let Err(err) = std::fs::remove_file(&report) {
                tracing::warn!(target: "timtapper::update", %err, "the helper's report wasn't deleted");
            }
        }
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
        Err(err) => tracing::warn!(target: "timtapper::update", %err, "the helper's report couldn't be read"),
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{PREFIX, report_path, report_path_for, write_report};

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
}
