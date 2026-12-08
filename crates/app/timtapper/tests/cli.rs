/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/07 14:59:22.213276
+ Revised: 	2026/12/08 03:07:33.725167
*/

//! The program's command line, run as a person would: `--version` prints the version and opens no window.

use std::io::Read;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

/// How long `--version` may take before the test calls it stuck on a window. Generous: a loaded machine took 22 s
/// to start the program, while a window left open never exits at all.
const STUCK: Duration = Duration::from_mins(2);

#[test]
fn version_prints_the_workspace_version_and_exits() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_timtapper"))
        .arg("--version")
        .env_remove("TIMTAPPER_TEST_VERSION")
        .stdout(Stdio::piped())
        .spawn()
        .expect("the program runs");
    let started = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().expect("the program can be waited on") {
            break status;
        }
        if started.elapsed() > STUCK {
            child.kill().expect("the stuck program can be stopped");
            panic!("--version was still running after {STUCK:?}: it waited on a window");
        }
        thread::sleep(Duration::from_millis(100));
    };
    let mut stdout = String::new();
    child
        .stdout
        .take()
        .expect("stdout is piped")
        .read_to_string(&mut stdout)
        .expect("stdout is text");
    assert!(status.success(), "{status:?}");
    assert_eq!(stdout, format!("Timtapper {}\n", env!("CARGO_PKG_VERSION")));
}
