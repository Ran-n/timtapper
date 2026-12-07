/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/07 14:59:22.213276
+ Revised: 	2026/12/07 15:15:37.781054
*/

//! The program's command line, run as a person would: `--version` prints the version and opens no window.

use std::process::Command;
use std::time::{Duration, Instant};

#[test]
fn version_prints_the_workspace_version_and_exits() {
    let started = Instant::now();
    let out = Command::new(env!("CARGO_BIN_EXE_timtapper"))
        .arg("--version")
        .env_remove("TIMTAPPER_TEST_VERSION")
        .output()
        .expect("the program runs");
    assert!(out.status.success(), "{out:?}");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        format!("Timtapper {}\n", env!("CARGO_PKG_VERSION"))
    );
    assert!(
        started.elapsed() < Duration::from_secs(10),
        "it exited without waiting on a window"
    );
}
