/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:58:00.550179
+ Revised: 	2026/12/22 20:48:39.073270
*/

//! The app's side of the sign-in window on Windows: it starts the window's process, sends it the configuration on
//! stdin, and reads its one answer from stdout. The window is stopped if it doesn't answer in time.

use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStderr, ChildStdout, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use crate::CHILD_ARG;
use crate::TARGET;
use crate::answer::Answer;
use crate::error::SignInError;
use crate::request::{Config, SignInRequest};
use crate::token::Session;

/// How long the window may take to close after its answer before it is stopped.
const REAP_WAIT: Duration = Duration::from_secs(5);
const REAP_POLL: Duration = Duration::from_millis(100);
/// How long the profile may stay locked by WebView2's processes after the window has closed.
const PROFILE_WAIT: Duration = Duration::from_secs(5);
/// How long a removed profile must stay gone to count as removed (WebView2's processes may still be writing to it).
const SETTLE_WAIT: Duration = Duration::from_millis(300);

/// The result of one sign-in window, started, configured, awaited and closed.
pub(crate) fn sign_in(request: &SignInRequest) -> Result<Session, SignInError> {
    reset_profile(&request.profile)?;
    let mut child = spawn(&request.program)?;
    let outcome = converse(&mut child, request);
    reap(&mut child);
    // the profile keeps TCG+'s session in its local storage: it goes once the answer is in, so the token is kept
    // only by the secret store
    if let Err(error) = remove_profile_when_free(&request.profile) {
        tracing::warn!(target: TARGET, %error, "the sign-in profile wasn't removed");
    }
    outcome
}

/// Empties the window's profile folder, so no earlier account stays signed in.
fn reset_profile(profile: &Path) -> Result<(), SignInError> {
    remove_profile(profile)
        .map_err(|error| SignInError::Failed(format!("could not clear the sign-in profile: {error}")))?;
    std::fs::create_dir_all(profile)
        .map_err(|error| SignInError::Failed(format!("could not create the sign-in profile: {error}")))
}

/// Removes the profile once WebView2's processes have let go of it, which takes a moment after the window closes. Those
/// processes can still write to it just after a removal, which brings the folder (and the site's storage) back, so it
/// counts as gone only when it is still gone a moment later.
fn remove_profile_when_free(profile: &Path) -> std::io::Result<()> {
    let deadline = Instant::now() + PROFILE_WAIT;
    loop {
        let removed = remove_profile(profile);
        if removed.is_ok() {
            thread::sleep(SETTLE_WAIT);
            if !profile.exists() {
                return Ok(());
            }
        }
        if Instant::now() >= deadline {
            return removed.and(Err(std::io::Error::other(
                "WebView2 kept writing to the sign-in profile",
            )));
        }
        thread::sleep(REAP_POLL);
    }
}

/// Removes the profile folder; a folder that isn't there is removed already.
fn remove_profile(profile: &Path) -> std::io::Result<()> {
    match std::fs::remove_dir_all(profile) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}

fn spawn(program: &Path) -> Result<Child, SignInError> {
    tracing::info!(target: TARGET, "opening the TCG+ sign-in window");
    Command::new(program)
        .arg(CHILD_ARG)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| SignInError::Failed(format!("could not start the sign-in window: {error}")))
}

fn converse(child: &mut Child, request: &SignInRequest) -> Result<Session, SignInError> {
    send_config(child, &Config::from(request))?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| SignInError::Failed("the sign-in window has no output".to_owned()))?;
    if let Some(stderr) = child.stderr.take() {
        forward_log(stderr);
    }
    let lines = read_lines(stdout);
    wait_answer(&lines, request.timeout)
}

/// Writes the configuration as one JSON line. The pipe stays open until the window is reaped.
fn send_config(child: &mut Child, config: &Config) -> Result<(), SignInError> {
    let mut line = serde_json::to_string(config)
        .map_err(|error| SignInError::Failed(format!("could not encode the configuration: {error}")))?;
    line.push('\n');
    let stdin = child
        .stdin
        .as_mut()
        .ok_or_else(|| SignInError::Failed("the sign-in window has no input".to_owned()))?;
    stdin
        .write_all(line.as_bytes())
        .and_then(|()| stdin.flush())
        .map_err(|error| SignInError::Failed(format!("could not configure the sign-in window: {error}")))
}

/// Reads the window's stdout line by line on a thread of its own, so the wait can time out.
fn read_lines(stdout: ChildStdout) -> Receiver<std::io::Result<String>> {
    let (send, receive) = mpsc::channel();
    thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            if send.send(line).is_err() {
                break;
            }
        }
    });
    receive
}

/// Copies the window's log lines (URLs without queries, never a token) into the app's log.
fn forward_log(stderr: ChildStderr) {
    thread::spawn(move || {
        for line in BufReader::new(stderr).lines().map_while(Result::ok) {
            tracing::info!(target: TARGET, "window: {line}");
        }
    });
}

fn wait_answer(lines: &Receiver<std::io::Result<String>>, timeout: Duration) -> Result<Session, SignInError> {
    match lines.recv_timeout(timeout) {
        Ok(Ok(line)) => Answer::parse(&line).map_err(SignInError::Failed)?.into_result(),
        Ok(Err(error)) => Err(SignInError::Failed(format!(
            "the sign-in window's answer couldn't be read: {error}"
        ))),
        Err(RecvTimeoutError::Disconnected) => Err(SignInError::Failed(
            "the sign-in window stopped without answering".to_owned(),
        )),
        Err(RecvTimeoutError::Timeout) => Err(SignInError::TimedOut),
    }
}

/// Waits for the window to close after its answer, then stops it if it is still open.
fn reap(child: &mut Child) {
    let deadline = Instant::now() + REAP_WAIT;
    while Instant::now() < deadline {
        match child.try_wait() {
            Ok(Some(_)) => return,
            Ok(None) => thread::sleep(REAP_POLL),
            Err(error) => {
                tracing::warn!(target: TARGET, %error, "could not check the sign-in window");
                break;
            }
        }
    }
    match child.kill() {
        Ok(()) => tracing::info!(target: TARGET, "stopped the sign-in window"),
        Err(error) => tracing::debug!(target: TARGET, %error, "the sign-in window had already closed"),
    }
    if let Err(error) = child.wait() {
        tracing::warn!(target: TARGET, %error, "the sign-in window's exit wasn't read");
    }
}
