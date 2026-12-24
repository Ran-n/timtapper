/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 15:46:43.072386
+ Revised: 	2026/12/25 00:04:28.536004
*/

//! The elevated helper's failure report: written beside the program, where the app reads it into its own log. Only an
//! administrator can write there, so nobody can lead the write elsewhere; the download folder is the person's, and any
//! program of theirs could turn it into a link. The helper still creates only a new file, never through an entry
//! already at that name, in a folder held while it writes (see [`pin_folder`]), for a program kept somewhere else. The
//! app can't delete the report there: the next helper does, and so does the uninstaller.

use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::download::PREFIX;

use super::pinned::pin_folder;

/// What a report's name adds to its download's.
const SUFFIX: &str = ".helper.txt";

/// Reports why the helper failed: beside this program, when its arguments name a download the app made; otherwise only
/// to the helper's error output, which is the console of a run by hand.
pub(super) fn report_failure(args: &[String], text: &str) {
    let report = std::env::current_exe()
        .ok()
        .and_then(|me| report_path(&me, Path::new(args.get(1)?)));
    if let Some(report) = report {
        write_report(&report, text);
    } else {
        tracing::error!(target: "timtapper::update", text, "no download the app made: no report is written");
    }
}

/// The report on `download` beside the program `exe`: `<download's name>.helper.txt`, only for a name the app gives its
/// downloads ([`PREFIX`]).
pub(super) fn report_path(exe: &Path, download: &Path) -> Option<PathBuf> {
    let name = download.file_name()?.to_str().filter(|name| name.starts_with(PREFIX))?;
    Some(exe.with_file_name(format!("{name}{SUFFIX}")))
}

/// Deletes the reports earlier runs left beside this program, so the one the app reads is this run's. Failures are
/// logged (to the helper's error output); a report already there is then never written over.
pub(super) fn clear_reports() {
    let cleared = std::env::current_exe().and_then(|me| clear_reports_beside(&me));
    if let Err(err) = cleared {
        tracing::warn!(target: "timtapper::update", %err, "an earlier helper report wasn't removed");
    }
}

fn clear_reports_beside(exe: &Path) -> io::Result<()> {
    let folder = exe
        .parent()
        .ok_or_else(|| io::Error::other("the program has no folder"))?;
    for entry in std::fs::read_dir(folder)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with(PREFIX) && name.ends_with(SUFFIX) {
            std::fs::remove_file(entry.path())?;
        }
    }
    Ok(())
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

/// The report the helper `exe` left on `download`, if any, logged in the app's own log. Returns whether there was one.
pub(super) fn log_report(exe: &Path, download: &Path) -> bool {
    let Some(report) = report_path(exe, download) else {
        return false;
    };
    match std::fs::read(&report) {
        Ok(bytes) => {
            let text = String::from_utf8_lossy(&bytes);
            tracing::warn!(target: "timtapper::update", helper = %text.trim(), "the elevated helper reported");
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

    use super::super::pinned::tests::junction;
    use super::{PREFIX, clear_reports_beside, log_report, pin_folder, report_path, write_report};

    #[test]
    fn the_report_goes_beside_the_program_under_the_downloads_name_and_only_for_one_the_app_made() {
        let exe = Path::new(r"C:\Program Files\Timtapper\timtapper.exe");
        let made = Path::new(r"C:\Users\x\updates").join(format!("{PREFIX}42-1"));
        let expected = exe.with_file_name(format!("{PREFIX}42-1.helper.txt"));
        assert_eq!(report_path(exe, &made), Some(expected));
        assert_eq!(report_path(exe, Path::new(r"C:\Users\x\notes.txt")), None);
    }

    #[test]
    fn a_run_clears_the_reports_before_it_and_nothing_else() {
        let dir = tempfile::tempdir().expect("folder");
        let exe = dir.path().join("timtapper.exe");
        let (first, second) = (Path::new("timtapper-update-9"), Path::new("timtapper-update-10"));
        let kept = [
            exe.clone(),
            dir.path().join("timtapper-update-9"),
            dir.path().join("my.helper.txt"),
        ];
        for file in &kept {
            std::fs::write(file, b"kept").expect("written");
        }
        write_report(&report_path(&exe, first).expect("a report"), "an earlier failure");
        clear_reports_beside(&exe).expect("cleared");
        assert!(!log_report(&exe, first), "nothing left to log");
        write_report(&report_path(&exe, second).expect("a report"), "this run's failure");
        assert!(log_report(&exe, second));
        assert!(kept.iter().all(|file| file.exists()));
    }

    #[test]
    fn a_report_never_writes_through_an_entry_already_at_its_name() {
        let dir = tempfile::tempdir().expect("folder");
        let protected = dir.path().join("protected.txt");
        std::fs::write(&protected, b"keep me").expect("written");
        let report = dir.path().join(format!("{PREFIX}42-1.helper.txt"));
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
