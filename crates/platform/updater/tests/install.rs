/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 03:07:35.792025
+ Revised: 	2026/12/21 08:11:48.851604
*/

//! Putting an update in place, on scratch files (never the test binary): the swap and its rollback, the start-up
//! cleanups, the elevation probe, the helper's command line, the restart, and the installed-app record.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;

use semver::Version;
use timtapper_updater::install::{
    Replacer, SwapExe, clean_leftovers, clean_old_copies, command_line, needs_elevation, relaunch, replace_verified,
};
use timtapper_updater::registration::{Record, Registration, same_folder, update};
use timtapper_updater::signature::hashes;

fn write(path: &Path, bytes: &[u8]) {
    std::fs::write(path, bytes).expect("write");
}

#[test]
fn the_swap_puts_the_download_in_place_and_leaves_no_copy() {
    let dir = tempfile::tempdir().expect("dir");
    let (exe, download) = (dir.path().join("timtapper.exe"), dir.path().join("download"));
    write(&exe, b"old");
    write(&download, b"new");
    SwapExe
        .replace(&download, &exe, &hashes::of(b"new").blake3)
        .expect("replaced");
    assert_eq!(std::fs::read(&exe).expect("read"), b"new");
    let names: Vec<String> = std::fs::read_dir(dir.path())
        .expect("list")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .collect();
    assert!(
        names.iter().all(|n| n == "timtapper.exe" || n == "download"),
        "{names:?}"
    );
}

#[test]
fn a_failed_swap_leaves_the_program_as_it_was() {
    let dir = tempfile::tempdir().expect("dir");
    let exe = dir.path().join("timtapper.exe");
    write(&exe, b"old");
    assert!(
        SwapExe
            .replace(&dir.path().join("missing"), &exe, &hashes::of(b"new").blake3)
            .is_err()
    );
    assert_eq!(std::fs::read(&exe).expect("read"), b"old");
    assert!(!dir.path().join("timtapper.exe.new").exists());
}

#[test]
fn the_start_up_cleanups_take_only_their_own_old_files() {
    let dir = tempfile::tempdir().expect("dir");
    let exe = dir.path().join("timtapper.exe");
    for name in [
        "timtapper.exe",
        "timtapper.exe.old",
        "timtapper.exe.old-42",
        "timtapper.exe.new",
        "timtapper.exe.staged",
        "notes.txt",
    ] {
        write(&dir.path().join(name), b"x");
    }
    clean_old_copies(&exe);
    let mut left: Vec<String> = std::fs::read_dir(dir.path())
        .expect("list")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .collect();
    left.sort();
    assert_eq!(left, ["notes.txt", "timtapper.exe"]);

    let downloads = tempfile::tempdir().expect("dir");
    write(&downloads.path().join("timtapper-update-1-2"), b"a fresh download");
    write(&downloads.path().join("other.bin"), b"not ours");
    clean_leftovers(downloads.path());
    assert!(
        downloads.path().join("timtapper-update-1-2").exists(),
        "a fresh download is left"
    );
    assert!(downloads.path().join("other.bin").exists());
}

#[test]
fn a_writable_folder_needs_no_elevation() {
    let dir = tempfile::tempdir().expect("dir");
    assert_eq!(needs_elevation(dir.path()), Ok(false));
    assert_eq!(
        std::fs::read_dir(dir.path()).expect("list").count(),
        0,
        "the probe is removed"
    );
    assert!(
        needs_elevation(&dir.path().join("missing")).is_err(),
        "another failure is reported as it is"
    );
}

#[test]
fn the_helpers_command_line_quotes_as_the_c_runtime_reads_it() {
    let args = [
        "--replace-installed",
        r"C:\Program Files\Timtapper\timtapper.exe",
        r"C:\a b\",
        r#"say "hi""#,
    ];
    let line = command_line(&args.map(String::from));
    assert_eq!(
        line,
        r#""--replace-installed" "C:\Program Files\Timtapper\timtapper.exe" "C:\a b\\" "say \"hi\"""#
    );
}

#[test]
fn a_restart_of_a_missing_program_says_so() {
    let error = relaunch(Path::new("Z:/no/such/timtapper.exe"), &[]).expect_err("refused");
    assert!(error.0.contains("couldn't be started"), "{error}");
}

/// An installed-app record in memory.
#[derive(Default)]
struct Memory(RefCell<HashMap<String, String>>);

impl Record for Memory {
    fn get(&self, name: &str) -> Option<String> {
        self.0.borrow().get(name).cloned()
    }

    fn set_text(&self, name: &str, value: &str) -> Result<(), String> {
        self.0.borrow_mut().insert(name.into(), value.into());
        Ok(())
    }

    fn set_number(&self, name: &str, value: u32) -> Result<(), String> {
        self.set_text(name, &value.to_string())
    }
}

fn installed_at(folder: &str, version: &str) -> Memory {
    let record = Memory::default();
    record.set_text("InstallLocation", folder).expect("set");
    record.set_text("DisplayVersion", version).expect("set");
    record
}

/// The installed-app record is Windows' own.
#[cfg(windows)]
#[test]
fn the_record_follows_the_running_version_only_for_its_own_folder() {
    let exe = Path::new(r"C:\Users\x\AppData\Local\Programs\Timtapper\timtapper.exe");
    let version = Version::new(1, 6, 0);
    let record = installed_at(r"c:\users\x\appdata\local\programs\timtapper\", "1.5.0");
    assert_eq!(update(Some(&record), exe, &version), Ok(Registration::Updated));
    assert_eq!(record.get("DisplayVersion").as_deref(), Some("1.6.0"));
    assert_eq!(record.get("DisplayName").as_deref(), Some("Timtapper"));
    assert_eq!(record.get("VersionMinor").as_deref(), Some("6"));
    assert_eq!(update(Some(&record), exe, &version), Ok(Registration::Current));

    let elsewhere = installed_at(r"D:\portable", "1.5.0");
    assert_eq!(update(Some(&elsewhere), exe, &version), Ok(Registration::Elsewhere));
    assert_eq!(elsewhere.get("DisplayVersion").as_deref(), Some("1.5.0"));
    assert_eq!(update(None, exe, &version), Ok(Registration::NotInstalled));
    let nowhere = Memory::default();
    nowhere.set_text("DisplayVersion", "1.5.0").expect("set");
    assert_eq!(update(Some(&nowhere), exe, &version), Ok(Registration::Elsewhere));
    assert_eq!(
        nowhere.get("DisplayVersion").as_deref(),
        Some("1.5.0"),
        "a record naming no folder is left alone"
    );
    assert!(
        !same_folder(Path::new(""), Path::new("")),
        "an empty location is nobody's"
    );
}

/// The installed-app record is Windows' own.
#[cfg(windows)]
#[test]
fn the_record_key_is_the_installers_app_id() {
    let iss =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../packaging/windows/timtapper.iss"))
            .expect("packaging/windows/timtapper.iss");
    assert!(
        iss.contains(&format!("AppId={{{}", timtapper_updater::registration::APP_ID)),
        "{iss}"
    );
    assert!(
        timtapper_updater::registration::UNINSTALL_KEY
            .ends_with(&format!("{}_is1", timtapper_updater::registration::APP_ID))
    );
}

/// Sets `path`'s modified time 41 minutes back: past the download limit plus the cleanup's margin.
fn age(path: &Path) {
    let then = std::time::SystemTime::now() - std::time::Duration::from_mins(41);
    std::fs::File::options()
        .write(true)
        .open(path)
        .and_then(|f| f.set_modified(then))
        .expect("dated");
}

#[cfg(not(target_os = "android"))]
#[test]
fn a_partial_download_is_removed_unless_a_run_holds_it_and_finished_ones_wait_out_the_limit() {
    let downloads = tempfile::tempdir().expect("dir");
    let at = |name: &str| downloads.path().join(name);
    let partial = at("timtapper-update-1-1.part");
    write(&partial, b"a partial file left by a run that quit");
    let live = at("timtapper-update-1-2.part");
    // a live download holds its partial file's lock while it writes it
    let writing = std::fs::File::create(&live).expect("created");
    writing.try_lock().expect("locked");
    let finished = at("timtapper-update-1-3");
    write(&finished, b"a verified download awaiting its installer");
    let aged = at("timtapper-update-1-4");
    write(&aged, b"an old download");
    age(&aged);
    write(&at("other.bin"), b"not ours");
    clean_leftovers(downloads.path());
    assert!(
        !partial.exists(),
        "a partial no run holds is removed at the next start, whatever its age"
    );
    assert!(live.exists(), "another run's partial download is kept");
    assert!(finished.exists(), "a finished download waits out the download limit");
    assert!(!aged.exists(), "past the limit it is a leftover");
    assert!(at("other.bin").exists(), "other files stay");
    drop(writing);
    clean_leftovers(downloads.path());
    assert!(!live.exists(), "once its run has ended, the partial is removed");
}

/// Android has no file locks, so a download there writes unlocked and its partial file goes only once older than any
/// download can be.
#[cfg(target_os = "android")]
#[test]
fn without_file_locks_a_partial_download_is_removed_only_once_past_the_limit() {
    let downloads = tempfile::tempdir().expect("dir");
    let at = |name: &str| downloads.path().join(name);
    let live = at("timtapper-update-1-1.part");
    write(&live, b"a download maybe still being written");
    let dead = at("timtapper-update-1-2.part");
    write(&dead, b"a partial file left by a run that quit long ago");
    age(&dead);
    clean_leftovers(downloads.path());
    assert!(
        live.exists(),
        "a partial no older than a download can be may still be written"
    );
    assert!(!dead.exists(), "past the limit no download can still be writing it");
}

#[test]
fn backslashes_before_a_quote_are_doubled_and_the_quote_escaped() {
    assert_eq!(command_line(&[r#"a\"b"#.to_owned()]), r#""a\\\"b""#);
    assert_eq!(command_line(&[r#"a\\"b"#.to_owned()]), r#""a\\\\\"b""#);
}

/// A folder this user may not create files in, for as long as it lives (Windows: a deny entry on it).
#[cfg(windows)]
struct Locked(tempfile::TempDir);

#[cfg(windows)]
impl Locked {
    fn new() -> Self {
        let dir = tempfile::tempdir().expect("dir");
        let done = std::process::Command::new("icacls")
            .arg(dir.path())
            .args(["/deny", "*S-1-1-0:(WD)"])
            .output()
            .expect("icacls runs");
        assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stdout));
        Self(dir)
    }
}

#[cfg(windows)]
impl Drop for Locked {
    fn drop(&mut self) {
        let done = std::process::Command::new("icacls")
            .arg(self.0.path())
            .args(["/remove:d", "*S-1-1-0"])
            .output()
            .expect("icacls runs");
        assert!(
            done.status.success(),
            "the deny entry stays: {}",
            String::from_utf8_lossy(&done.stdout)
        );
    }
}

#[cfg(windows)]
#[test]
fn a_folder_that_refuses_new_files_needs_elevation() {
    let locked = Locked::new();
    assert_eq!(needs_elevation(locked.0.path()), Ok(true));
}

#[test]
fn a_download_that_changed_after_its_check_is_never_swapped_in() {
    let dir = tempfile::tempdir().expect("dir");
    let (exe, download) = (dir.path().join("timtapper.exe"), dir.path().join("download"));
    write(&exe, b"old");
    write(&download, b"checked");
    let checked = hashes::of(b"checked").blake3;
    write(&download, b"swapped");
    let refused = replace_verified(&SwapExe, &download, &checked, &exe).expect_err("changed");
    assert_eq!(refused.0, "the update changed after it was checked");
    assert_eq!(std::fs::read(&exe).expect("read"), b"old");
    assert!(!dir.path().join("timtapper.exe.new").exists());
}

#[test]
fn an_unchanged_download_is_swapped_in_whatever_the_hash_s_case() {
    let dir = tempfile::tempdir().expect("dir");
    let (exe, download) = (dir.path().join("timtapper.exe"), dir.path().join("download"));
    write(&exe, b"old");
    write(&download, b"checked");
    let checked = hashes::of(b"checked").blake3.to_ascii_uppercase();
    replace_verified(&SwapExe, &download, &checked, &exe).expect("replaced");
    assert_eq!(std::fs::read(&exe).expect("read"), b"checked");
}

#[test]
fn a_folder_that_cannot_be_listed_is_left_alone_without_a_panic() {
    let dir = tempfile::tempdir().expect("dir");
    let file = dir.path().join("a-file");
    write(&file, b"not a folder");
    clean_leftovers(&file);
    clean_leftovers(&dir.path().join("missing"));
    clean_old_copies(&file.join("timtapper.exe"));
    assert!(file.is_file());
}
