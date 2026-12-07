/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 23:59:16.488227
+ Revised: 	2026/12/07 00:18:40.438216
*/

//! The one-time move of the data folder (`migrate`, `prepare_from`): every case of TODO item 26's behaviour, on real
//! folders in a temporary directory, with file operations failed on purpose where a case needs it.

use std::cell::Cell;
use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

use timtapper_paths::migrate::{Files, RealFiles, migrate};
use timtapper_paths::{Migration, OVERRIDE_ENV};

/// A Python-era data folder under `root`: the database, settings and a portrait, as the app keeps them.
fn old_folder(root: &Path) -> PathBuf {
    let data = root.join("Your Company").join("Timtapper").join("data");
    std::fs::create_dir_all(data.join("leaders")).expect("folders");
    std::fs::write(data.join("timtapper.db"), b"SQLite format 3\0events...").expect("db");
    std::fs::write(data.join("settings.json"), br#"{"lang":"gl"}"#).expect("settings");
    std::fs::write(data.join("leaders").join("OP01-001.webp"), [7u8; 300]).expect("portrait");
    data
}

/// Every file under `root` with its bytes, by relative path.
fn contents(root: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut found = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).expect("read dir").map(|e| e.expect("entry")) {
            if entry.path().is_dir() {
                stack.push(entry.path());
            } else {
                let relative = entry.path().strip_prefix(root).expect("inside").to_path_buf();
                found.push((relative, std::fs::read(entry.path()).expect("read")));
            }
        }
    }
    found.sort();
    found
}

fn new_folder(root: &Path) -> PathBuf {
    root.join("Breren").join("timtapper").join("data")
}

/// Real files, except a rename that fails (another volume) and, after `copies_ok` copies, copies that fail or write
/// other bytes.
struct Failing {
    copies_ok: usize,
    copied: Cell<usize>,
    corrupt: bool,
}

impl Failing {
    fn rename_only() -> Self {
        Self {
            copies_ok: usize::MAX,
            copied: Cell::new(0),
            corrupt: false,
        }
    }
}

impl Files for Failing {
    fn rename(&self, _: &Path, _: &Path) -> io::Result<()> {
        Err(io::Error::new(io::ErrorKind::CrossesDevices, "another volume"))
    }

    fn copy(&self, from: &Path, to: &Path) -> io::Result<()> {
        if self.copied.get() >= self.copies_ok {
            return Err(io::Error::other("no space left"));
        }
        self.copied.set(self.copied.get() + 1);
        if self.corrupt {
            return std::fs::write(to, b"other bytes");
        }
        RealFiles.copy(from, to)
    }
}

#[test]
fn only_the_old_folder_is_moved_with_every_byte_the_same() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let old = old_folder(tmp.path());
    let before = contents(&old);
    let new = new_folder(tmp.path());
    let moved = migrate(&old, &new, &RealFiles).expect("moves");
    assert_eq!(
        moved,
        Migration::Moved {
            from: old.clone(),
            to: new.clone(),
            leftovers: vec![]
        }
    );
    assert_eq!(contents(&new), before);
    assert!(!old.exists());
    assert!(
        !tmp.path().join("Your Company").exists(),
        "the empty old parents went too"
    );
}

#[test]
fn a_failed_rename_falls_back_to_a_checked_copy() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let old = old_folder(tmp.path());
    let before = contents(&old);
    let new = new_folder(tmp.path());
    let moved = migrate(&old, &new, &Failing::rename_only()).expect("copies");
    assert!(
        matches!(moved, Migration::Moved { ref leftovers, .. } if leftovers.is_empty()),
        "{moved:?}"
    );
    assert_eq!(contents(&new), before);
    assert!(!old.exists());
}

#[test]
fn a_failed_copy_leaves_the_old_folder_whole_and_no_new_folder() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let old = old_folder(tmp.path());
    let before = contents(&old);
    let new = new_folder(tmp.path());
    let files = Failing {
        copies_ok: 1,
        ..Failing::rename_only()
    };
    let err = migrate(&old, &new, &files).expect_err("fails");
    assert_eq!((&err.from, &err.to), (&old, &new));
    assert!(err.reason.contains("no space left"), "{err}");
    assert_eq!(contents(&old), before);
    assert!(
        !tmp.path().join("Breren").exists(),
        "no new folder, nor the parents it made"
    );
}

#[test]
fn a_copy_with_other_bytes_is_refused() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let old = old_folder(tmp.path());
    let new = new_folder(tmp.path());
    let files = Failing {
        corrupt: true,
        ..Failing::rename_only()
    };
    let err = migrate(&old, &new, &files).expect_err("refused");
    assert!(err.reason.contains("changed in the copy"), "{err}");
    assert!(old.join("timtapper.db").is_file() && !new.exists());
}

#[test]
fn when_both_exist_nothing_changes() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let old = old_folder(tmp.path());
    let new = new_folder(tmp.path());
    std::fs::create_dir_all(&new).expect("new");
    std::fs::write(new.join("timtapper.db"), b"newer").expect("db");
    let (old_before, new_before) = (contents(&old), contents(&new));
    let found = migrate(&old, &new, &RealFiles).expect("answers");
    assert_eq!(
        found,
        Migration::BothExist {
            old: old.clone(),
            new: new.clone()
        }
    );
    assert_eq!((contents(&old), contents(&new)), (old_before, new_before));
}

#[test]
fn with_no_old_folder_there_is_nothing_to_do() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let new = new_folder(tmp.path());
    assert_eq!(
        migrate(&tmp.path().join("missing"), &new, &RealFiles).expect("answers"),
        Migration::Nothing
    );
    assert!(!new.exists());
}

#[test]
fn an_old_parent_still_holding_the_python_apps_files_stays() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let old = old_folder(tmp.path());
    let prefs = old.parent().expect("parent").join("shared_preferences.json");
    std::fs::write(&prefs, b"{}").expect("prefs");
    migrate(&old, &new_folder(tmp.path()), &RealFiles).expect("moves");
    assert!(
        prefs.is_file(),
        "the Python app's own preferences are item 32's to read"
    );
}

fn env_of(pairs: Vec<(&'static str, OsString)>) -> impl Fn(&str) -> Option<OsString> {
    move |name| pairs.iter().find(|(k, _)| *k == name).map(|(_, v)| v.clone())
}

#[test]
fn the_override_folder_is_never_moved() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let old = old_folder(tmp.path());
    let env = env_of(vec![
        ("APPDATA", tmp.path().into()),
        (OVERRIDE_ENV, tmp.path().join("scratch").into()),
    ]);
    assert_eq!(
        timtapper_paths::prepare_from(&env, &RealFiles).expect("answers"),
        Migration::Nothing
    );
    assert!(old.join("timtapper.db").is_file());
}

#[cfg(target_os = "windows")]
#[test]
fn prepare_moves_the_appdata_folder_to_breren_s() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let old = old_folder(tmp.path());
    let env = env_of(vec![("APPDATA", tmp.path().into())]);
    let moved = timtapper_paths::prepare_from(&env, &RealFiles).expect("moves");
    assert!(
        matches!(moved, Migration::Moved { ref to, .. } if *to == new_folder(tmp.path())),
        "{moved:?}"
    );
    assert!(!old.exists() && new_folder(tmp.path()).join("timtapper.db").is_file());
}

#[test]
fn a_failed_move_says_what_and_why() {
    let err = timtapper_paths::MigrateError {
        from: PathBuf::from("old"),
        to: PathBuf::from("new"),
        reason: "no space left".into(),
    };
    assert_eq!(err.to_string(), "old couldn't be moved to new: no space left");
}

/// A file held open by another program that lets others read it but not delete it, as a virus scanner might.
#[cfg(target_os = "windows")]
fn held_for_reading(path: &Path) -> std::fs::File {
    use std::os::windows::fs::OpenOptionsExt;
    const FILE_SHARE_READ: u32 = 1;
    std::fs::OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .open(path)
        .expect("held")
}

#[cfg(target_os = "windows")]
#[test]
fn a_file_held_open_is_copied_and_the_old_folder_named_as_left_behind() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let old = old_folder(tmp.path());
    let before = contents(&old);
    let new = new_folder(tmp.path());
    let held = held_for_reading(&old.join("timtapper.db"));
    let moved = migrate(&old, &new, &RealFiles).expect("copies");
    drop(held);
    let Migration::Moved { leftovers, .. } = moved else {
        panic!("{moved:?}");
    };
    assert_eq!(leftovers.len(), 1, "{leftovers:?}");
    assert!(leftovers[0].contains("copied, but not deleted"), "{leftovers:?}");
    assert_eq!(contents(&new), before);
}
