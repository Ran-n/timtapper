/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:22.940312
+ Revised: 	2026/12/20 12:27:07.745925
*/

//! Values kept between runs, written whole, and a broken file named.

#![cfg(not(target_arch = "wasm32"))]

use timtapper_prefs::{OpenError, Prefs};

#[test]
fn values_survive_a_restart() {
    let dir = tempfile::tempdir().expect("dir");
    let path = dir.path().join("sub/settings.json");
    let mut prefs = Prefs::open(&path).expect("no file yet");
    assert_eq!(prefs.get("theme"), None);
    prefs.set("theme", "dark").expect("written");
    prefs.set("leaders_checked", "1800000000").expect("written");
    let again = Prefs::open(&path).expect("reads");
    assert_eq!(
        (again.get("theme").as_deref(), again.get("leaders_checked").as_deref()),
        (Some("dark"), Some("1800000000"))
    );
    assert!(!dir.path().join("sub/settings.json.part").exists());
}

#[test]
fn a_broken_file_is_an_error_naming_it() {
    let dir = tempfile::tempdir().expect("dir");
    let path = dir.path().join("settings.json");
    std::fs::write(&path, "{not json").expect("written");
    let err = Prefs::open(&path).expect_err("refused");
    assert!(err.to_string().contains("settings.json"), "{err}");
}

#[test]
fn a_place_that_cant_be_written_is_an_error_and_the_value_is_not_changed() {
    let dir = tempfile::tempdir().expect("dir");
    std::fs::write(dir.path().join("file"), "").expect("a file where a folder would go");
    let mut prefs = Prefs::open(&dir.path().join("file").join("settings.json")).expect("nothing there yet");
    assert!(prefs.set("k", "v").is_err());
    assert_eq!(prefs.get("k"), None, "the value changes only once the file has it");
}

#[test]
fn a_refused_write_keeps_the_value_the_file_already_had() {
    let dir = tempfile::tempdir().expect("dir");
    let path = dir.path().join("settings.json");
    let mut prefs = Prefs::open(&path).expect("no file yet");
    prefs.set("theme", "dark").expect("written");
    // a folder where the temporary file goes: the write is refused after the file was read
    std::fs::create_dir(dir.path().join("settings.json.part")).expect("folder");
    assert!(prefs.set("theme", "light").is_err());
    assert_eq!(prefs.get("theme").as_deref(), Some("dark"));
    assert_eq!(Prefs::open(&path).expect("reads").get("theme").as_deref(), Some("dark"));
}

#[test]
fn a_file_that_cant_be_read_is_an_error_naming_it() {
    let dir = tempfile::tempdir().expect("dir");
    // a folder where the file should be: it exists, but can't be read as one
    let Err(err) = Prefs::open(dir.path()) else {
        panic!("a folder read as settings");
    };
    assert!(err.to_string().contains(&dir.path().display().to_string()), "{err}");
}

#[test]
fn an_empty_start_replaces_a_broken_file_on_the_first_save() {
    let dir = tempfile::tempdir().expect("dir");
    let path = dir.path().join("settings.json");
    std::fs::write(&path, "not json").expect("broken");
    let mut prefs = Prefs::empty(&path);
    assert_eq!(prefs.get("theme"), None);
    prefs.set("theme", "light").expect("written");
    assert_eq!(
        Prefs::open(&path).expect("reads").get("theme").as_deref(),
        Some("light")
    );
}

#[test]
fn a_folder_that_cant_be_made_is_an_error_and_the_value_is_not_changed() {
    let dir = tempfile::tempdir().expect("dir");
    std::fs::write(dir.path().join("blocker"), b"a file").expect("file");
    let mut prefs = Prefs::empty(&dir.path().join("blocker").join("settings.json"));
    let err = prefs.set("theme", "dark").expect_err("can't write");
    assert!(err.contains("blocker"), "{err}");
    assert_eq!(
        prefs.get("theme"),
        None,
        "a value the file doesn't hold is not remembered"
    );
}

#[test]
fn two_copies_keep_each_others_settings() {
    let dir = tempfile::tempdir().expect("dir");
    let path = dir.path().join("settings.json");
    let mut first = Prefs::open(&path).expect("no file yet");
    let mut second = Prefs::open(&path).expect("no file yet");
    first.set("lang", "es").expect("written");
    second.set("theme", "dark").expect("written");
    let again = Prefs::open(&path).expect("reads");
    assert_eq!(
        (again.get("lang").as_deref(), again.get("theme").as_deref()),
        (Some("es"), Some("dark")),
        "the second save changes only its own key"
    );
    assert_eq!(
        second.get("lang").as_deref(),
        Some("es"),
        "memory takes what the file holds"
    );
}

#[test]
fn a_broken_file_found_at_a_save_is_kept_aside_and_the_save_goes_on() {
    let dir = tempfile::tempdir().expect("dir");
    let path = dir.path().join("settings.json");
    std::fs::write(&path, "{ broken").expect("broken");
    let mut prefs = Prefs::empty(&path);
    prefs.set("theme", "light").expect("written");
    let kept = std::fs::read_to_string(dir.path().join("settings.unreadable.json")).expect("kept");
    assert_eq!(kept, "{ broken");
    assert_eq!(
        Prefs::open(&path).expect("reads").get("theme").as_deref(),
        Some("light")
    );
}

#[test]
fn a_file_that_cannot_be_read_at_a_save_is_left_alone() {
    let dir = tempfile::tempdir().expect("dir");
    let path = dir.path().join("settings.json");
    let mut prefs = Prefs::open(&path).expect("no file yet");
    prefs.set("theme", "dark").expect("written");
    // the file is replaced by a folder: it exists, but no save can read it as the settings
    std::fs::remove_file(&path).expect("removed");
    std::fs::create_dir(&path).expect("folder");
    assert!(prefs.set("theme", "light").is_err());
    assert!(path.is_dir(), "nothing was written over it");
    assert_eq!(prefs.get("theme").as_deref(), Some("dark"));
}

#[test]
fn open_tells_a_broken_file_from_one_that_cannot_be_read() {
    let dir = tempfile::tempdir().expect("dir");
    let broken = dir.path().join("broken.json");
    std::fs::write(&broken, "{not json").expect("written");
    assert!(matches!(Prefs::open(&broken), Err(OpenError::Corrupt(_))));
    assert!(matches!(Prefs::open(dir.path()), Err(OpenError::Unreadable(_))));
}
