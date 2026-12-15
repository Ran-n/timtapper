/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:35:25.734359
+ Revised: 	2026/12/08 06:36:53.053402
*/

//! The data folder: the override wins, else the platform's (on Windows Breren's, moved from the Python app's).

use std::ffi::OsString;

use timtapper_paths::{DataDir, OVERRIDE_ENV, PathError, data_dir_from};

fn env_of(pairs: Vec<(&'static str, OsString)>) -> impl Fn(&str) -> Option<OsString> {
    move |name| pairs.iter().find(|(k, _)| *k == name).map(|(_, v)| v.clone())
}

#[test]
fn the_override_wins_and_is_created() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let wanted = tmp.path().join("nested").join("data");
    let env = env_of(vec![
        (OVERRIDE_ENV, wanted.clone().into()),
        ("APPDATA", "C:/nowhere".into()),
    ]);
    assert_eq!(
        data_dir_from(&env).expect("resolves"),
        DataDir::Override(wanted.clone())
    );
    assert!(wanted.is_dir());
}

#[test]
fn an_empty_override_is_ignored() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let env = env_of(vec![
        (OVERRIDE_ENV, "".into()),
        ("APPDATA", tmp.path().into()),
        ("HOME", tmp.path().into()),
    ]);
    assert!(matches!(data_dir_from(&env).expect("resolves"), DataDir::Platform(_)));
}

#[cfg(target_os = "windows")]
#[test]
fn windows_uses_breren_s_folder() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let env = env_of(vec![("APPDATA", tmp.path().into())]);
    let dir = data_dir_from(&env).expect("resolves");
    assert_eq!(
        dir,
        DataDir::Platform(tmp.path().join("Breren").join("timtapper").join("data"))
    );
    assert!(dir.path().is_dir());
}

#[cfg(target_os = "windows")]
#[test]
fn the_old_windows_folder_is_the_flet_app_s() {
    let env = env_of(vec![("APPDATA", "C:/roaming".into())]);
    assert_eq!(
        timtapper_paths::legacy_dir(&env),
        Some(
            std::path::PathBuf::from("C:/roaming")
                .join("Your Company")
                .join("Timtapper")
                .join("data")
        )
    );
}

#[cfg(target_os = "windows")]
#[test]
fn the_python_app_s_settings_sit_beside_its_old_data_folder() {
    let env = env_of(vec![("APPDATA", "C:/roaming".into())]);
    assert_eq!(
        timtapper_paths::python_settings_from(&env),
        Some(
            std::path::PathBuf::from("C:/roaming")
                .join("Your Company")
                .join("Timtapper")
                .join("shared_preferences.json")
        )
    );
    assert_eq!(timtapper_paths::python_settings_from(&env_of(vec![])), None);
    // a test's or a portable copy's own data folder: the person's Python settings stay unread
    let overridden = env_of(vec![
        ("APPDATA", "C:/roaming".into()),
        (timtapper_paths::OVERRIDE_ENV, "C:/scratch".into()),
    ]);
    assert_eq!(timtapper_paths::python_settings_from(&overridden), None);
}

#[cfg(target_os = "windows")]
#[test]
fn windows_without_appdata_says_so() {
    let env = env_of(vec![]);
    assert!(matches!(data_dir_from(&env), Err(PathError::Unknown(_))));
}

#[test]
fn a_folder_that_cannot_be_made_is_reported() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let file = tmp.path().join("a-file");
    std::fs::write(&file, b"x").expect("write");
    let env = env_of(vec![(OVERRIDE_ENV, file.join("below").into())]);
    assert!(matches!(data_dir_from(&env), Err(PathError::Create(_, _))));
}
