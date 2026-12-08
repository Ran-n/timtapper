/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/07 00:18:13.353451
+ Revised: 	2026/12/08 16:18:05.681444
*/

//! The calls that read this process's own environment (`data_dir`, `db_path`, `prepare`) and the run-long fallback a
//! failed move sets. A test can't change its own environment safely, so each case runs `child` in a copy of this
//! test program with the environment it needs, and reads what it printed.

use std::path::Path;
use std::process::Command;

use timtapper_paths::{
    DataDir, Migration, OVERRIDE_ENV, data_dir, db_path, prepare, python_settings, python_settings_from,
};

/// Which case the child runs; unset in a normal run, where `child` does nothing.
const CASE: &str = "TIMTAPPER_PATHS_CASE";

/// Runs `case` in a child with `vars` (and no override unless named), returning the lines it printed.
fn run_child(case: &str, vars: &[(&str, &Path)]) -> Vec<String> {
    let done = Command::new(std::env::current_exe().expect("this test program"))
        .args(["child", "--exact", "--ignored", "--nocapture", "--test-threads=1"])
        .env_remove(OVERRIDE_ENV)
        .env(CASE, case)
        .envs(vars.iter().map(|(name, value)| (*name, *value)))
        .output()
        .expect("the child runs");
    let out = String::from_utf8_lossy(&done.stdout).into_owned();
    assert!(done.status.success(), "{out}{}", String::from_utf8_lossy(&done.stderr));
    out.lines()
        // the first answer follows libtest's "test child ... " on its line
        .filter_map(|line| line.split_once("ANSWER ").map(|(_, answer)| answer.to_owned()))
        .collect()
}

#[test]
#[ignore = "run by the other tests, in a child process with its own environment"]
fn child() {
    let Ok(case) = std::env::var(CASE) else {
        return;
    };
    match case.as_str() {
        "resolve" => {
            println!("ANSWER {:?}", prepare());
            println!("ANSWER {:?}", data_dir().expect("a data folder"));
            println!("ANSWER {}", db_path().expect("a database path").display());
        }
        "fallback" => {
            let err = prepare().expect_err("the move fails");
            println!("ANSWER {}", err.from.display());
            println!("ANSWER {:?}", data_dir().expect("a data folder"));
        }
        "python_settings" => println!("ANSWER {:?}", python_settings()),
        other => panic!("no case {other}"),
    }
}

#[test]
fn the_override_is_read_from_the_environment() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let wanted = tmp.path().join("data");
    let answers = run_child("resolve", &[(OVERRIDE_ENV, &wanted)]);
    assert_eq!(
        answers,
        [
            format!("{:?}", Ok::<_, ()>(Migration::Nothing)),
            format!("{:?}", DataDir::Override(wanted.clone())),
            wanted.join("timtapper.db").display().to_string(),
        ]
    );
}

#[cfg(target_os = "windows")]
#[test]
fn without_an_override_windows_uses_appdata() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let answers = run_child("resolve", &[("APPDATA", tmp.path())]);
    let new = tmp.path().join("Breren").join("timtapper").join("data");
    assert_eq!(answers[1], format!("{:?}", DataDir::Platform(new.clone())));
    assert!(new.is_dir());
}

#[cfg(target_os = "windows")]
#[test]
fn after_a_failed_move_the_old_folder_is_used_for_the_rest_of_the_run() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let old = tmp.path().join("Your Company").join("Timtapper").join("data");
    std::fs::create_dir_all(&old).expect("old folder");
    std::fs::write(old.join("timtapper.db"), b"SQLite format 3\0").expect("db");
    // a file where the new folder's parent must go: the move can't start
    std::fs::write(tmp.path().join("Breren"), b"in the way").expect("blocker");
    let answers = run_child("fallback", &[("APPDATA", tmp.path())]);
    assert_eq!(
        answers,
        [old.display().to_string(), format!("{:?}", DataDir::Legacy(old.clone()))]
    );
    assert!(old.join("timtapper.db").is_file());
}

#[cfg(target_os = "windows")]
#[test]
fn the_python_settings_are_looked_for_beside_the_old_data_folder_in_appdata() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let answers = run_child("python_settings", &[("APPDATA", tmp.path())]);
    let appdata = tmp.path().as_os_str().to_owned();
    let expected = python_settings_from(&|name| (name == "APPDATA").then(|| appdata.clone()));
    assert!(
        expected
            .as_ref()
            .is_some_and(|p| p.starts_with(tmp.path()) && p.ends_with("shared_preferences.json"))
    );
    assert_eq!(answers, [format!("{expected:?}")]);
}
