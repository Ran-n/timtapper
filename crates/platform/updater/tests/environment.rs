/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/07 00:22:19.556037
+ Revised: 	2026/12/21 11:38:12.011827
*/

//! What a debug build reads from its environment so the tests can act as a release (`TIMTAPPER_RELEASE_TARGET`,
//! `TIMTAPPER_UPDATE_SOURCES`, `TIMTAPPER_UPDATE_KEY`, `TIMTAPPER_UPDATE_DIR`) and what it uses without them. A test
//! can't change its own environment safely, so each case runs `child` in a copy of this test program with the
//! environment it needs, and reads what it printed.

#[path = "support/server.rs"]
mod server;

use std::process::Command;

use server::{Reply, Server};
use timtapper_updater::install::download_folder;
use timtapper_updater::signature::{RELEASE_KEYS, helper_keys, trusted_keys};
use timtapper_updater::source::HttpSource;
use timtapper_updater::target::release_target;

/// Unset in a normal run, where `child` does nothing.
const CASE: &str = "TIMTAPPER_UPDATER_CASE";
const OVERRIDES: [&str; 4] = [
    "TIMTAPPER_RELEASE_TARGET",
    "TIMTAPPER_UPDATE_SOURCES",
    "TIMTAPPER_UPDATE_KEY",
    "TIMTAPPER_UPDATE_DIR",
];

/// Runs `child` with no override but `vars`, and without `removed`; the lines it answered.
fn run_child(vars: &[(&str, &str)], removed: &[&str]) -> Vec<String> {
    let mut command = Command::new(std::env::current_exe().expect("this test program"));
    command.args(["child", "--exact", "--ignored", "--nocapture", "--test-threads=1"]);
    for name in OVERRIDES.iter().chain(removed) {
        command.env_remove(name);
    }
    let done = command
        .env(CASE, "1")
        .envs(vars.iter().copied())
        .output()
        .expect("the child runs");
    let out = String::from_utf8_lossy(&done.stdout).into_owned();
    assert!(done.status.success(), "{out}{}", String::from_utf8_lossy(&done.stderr));
    // the first answer follows libtest's "test child ... " on its line
    out.lines()
        .filter_map(|line| line.split_once("ANSWER ").map(|(_, answer)| answer.to_owned()))
        .collect()
}

#[test]
#[ignore = "run by the other tests, in a child process with its own environment"]
fn child() {
    if std::env::var_os(CASE).is_none() {
        return;
    }
    println!("ANSWER target {:?}", release_target());
    println!(
        "ANSWER keys {:?}",
        trusted_keys().map(|keys| keys
            .iter()
            .map(timtapper_updater::signature::PublicKey::to_hex)
            .collect::<Vec<_>>())
    );
    println!(
        "ANSWER helper {:?}",
        helper_keys().map(|keys| keys
            .iter()
            .map(timtapper_updater::signature::PublicKey::to_hex)
            .collect::<Vec<_>>())
    );
    println!("ANSWER folder {:?}", download_folder().map_err(|e| e.to_string()));
    for source in HttpSource::both() {
        // asked only when a test server stands in for the forges: a test never asks the real ones
        let answer = if std::env::var_os("TIMTAPPER_UPDATE_SOURCES").is_some() {
            format!("{:?}", source.latest().err())
        } else {
            "not asked".into()
        };
        println!("ANSWER source {} {answer}", source.name());
    }
}

fn answer<'a>(answers: &'a [String], what: &str) -> &'a str {
    answers
        .iter()
        .find_map(|a| a.strip_prefix(what).and_then(|rest| rest.strip_prefix(' ')))
        .unwrap_or_else(|| panic!("no {what} in {answers:?}"))
}

#[test]
fn without_overrides_a_build_from_source_uses_the_built_in_keys_forges_and_cache() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let cache = tmp.path().to_str().expect("text");
    let answers = run_child(&[("LOCALAPPDATA", cache), ("XDG_CACHE_HOME", cache)], &[]);
    assert_eq!(answer(&answers, "target"), "None");
    assert_eq!(
        answer(&answers, "keys"),
        format!("Ok({:?})", RELEASE_KEYS.map(str::to_owned))
    );
    let folder = tmp.path().join("Timtapper").join("updates");
    assert_eq!(answer(&answers, "folder"), format!("Ok({folder:?})"));
    assert_eq!(answer(&answers, "source GitHub"), "not asked");
    assert_eq!(answer(&answers, "source GitLab"), "not asked");
}

#[test]
fn a_debug_build_takes_the_tests_target_key_folder_and_servers() {
    let server = Server::start();
    server.route("/gh", Reply::status(503));
    server.route("/gl", Reply::ok("not a release"));
    let sources = format!("{}|{}", server.url("/gh"), server.url("/gl"));
    let answers = run_child(
        &[
            ("TIMTAPPER_RELEASE_TARGET", "android-x86_64"),
            ("TIMTAPPER_UPDATE_KEY", RELEASE_KEYS[1]),
            ("TIMTAPPER_UPDATE_DIR", "scratch-updates"),
            ("TIMTAPPER_UPDATE_SOURCES", &sources),
        ],
        &[],
    );
    assert_eq!(answer(&answers, "target"), "Some(Android(X86_64))");
    assert_eq!(answer(&answers, "keys"), format!("Ok([{:?}])", RELEASE_KEYS[1]));
    assert_eq!(answer(&answers, "folder"), "Ok(\"scratch-updates\")");
    assert_eq!(
        answer(&answers, "source GitHub"),
        "Some(Status(503))",
        "plain HTTP to the test server"
    );
    let gitlab = answer(&answers, "source GitLab");
    assert!(
        gitlab.starts_with("Some(") && !gitlab.contains("Status"),
        "read, not refused: {gitlab}"
    );
    assert_eq!((server.hits("/gh"), server.hits("/gl")), (1, 1));
}

#[test]
fn the_elevated_helper_never_takes_a_key_from_the_environment() {
    // a user can set variables the administrator's copy also gets: only compiled-in keys may reach it
    let answers = run_child(&[("TIMTAPPER_UPDATE_KEY", RELEASE_KEYS[1])], &[]);
    assert_eq!(answer(&answers, "keys"), format!("Ok([{:?}])", RELEASE_KEYS[1]));
    assert_eq!(
        answer(&answers, "helper"),
        format!("Ok({:?})", RELEASE_KEYS.map(str::to_owned))
    );
}

#[test]
fn an_unknown_target_is_a_build_from_source_and_a_bad_key_an_error() {
    let answers = run_child(
        &[
            ("TIMTAPPER_RELEASE_TARGET", "plan9"),
            ("TIMTAPPER_UPDATE_KEY", "not hex"),
        ],
        &[],
    );
    assert_eq!(answer(&answers, "target"), "None");
    assert!(answer(&answers, "keys").starts_with("Err("), "{answers:?}");
}

#[test]
fn a_system_naming_no_cache_folder_is_an_error() {
    let answers = run_child(&[], &["LOCALAPPDATA", "XDG_CACHE_HOME"]);
    assert_eq!(answer(&answers, "folder"), "Err(\"the system names no cache folder\")");
}
