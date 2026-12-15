/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 13:30:00.000000
+ Revised: 	2026/12/15 13:58:30.390002
*/

//! Waiting for the elevated helper (`elevated.rs`) on Windows. A wait that ends, or runs out, is told apart from one
//! that fails: a failed wait (a handle that isn't a process, say) is an error with Windows' own code, never the
//! "took too long" of a helper that may still be running, because then the app can't tell what the helper did.

use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT};
use windows_sys::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject};

use super::InstallError;

/// How long the app waits for the helper. A copy and a few hash checks take seconds; ten minutes covers a slow disk
/// or a person who answers a second prompt. Past it the app stops waiting rather than hang on a helper it can't see.
pub const HELPER_WAIT_MS: u32 = 10 * 60 * 1000;

/// Reads a wait's answer: `Ok(true)` when the process ended, `Ok(false)` when it was still running at the timeout, and
/// an error naming Windows' `last_error` for any other answer (`WAIT_FAILED`).
///
/// # Errors
/// [`InstallError`] when the wait itself failed.
pub fn read_wait(answer: u32, last_error: u32) -> Result<bool, InstallError> {
    match answer {
        WAIT_OBJECT_0 => Ok(true),
        WAIT_TIMEOUT => Ok(false),
        _ => Err(InstallError(format!(
            "waiting for the update with administrator rights failed (error {last_error})"
        ))),
    }
}

/// Waits up to `timeout_ms` for `process`; whether it ended.
///
/// # Errors
/// [`InstallError`] when the wait failed, with Windows' error code.
///
/// # Safety
/// `process` is a process handle this thread may wait on.
#[expect(
    unsafe_code,
    reason = "WaitForSingleObject on the helper's process handle, which the caller owns"
)]
pub unsafe fn wait_for_helper(process: HANDLE, timeout_ms: u32) -> Result<bool, InstallError> {
    // SAFETY: the caller's contract
    let answer = unsafe { WaitForSingleObject(process, timeout_ms) };
    // SAFETY: reads this thread's last error, as the wait left it
    let last_error = unsafe { GetLastError() };
    read_wait(answer, last_error)
}

/// Waits for the helper up to [`HELPER_WAIT_MS`], closes its handle, and returns its exit code, or `None` when it was
/// still running. A failed wait is logged and returned as an error; the handle is closed either way.
///
/// # Errors
/// [`InstallError`] when the wait failed.
///
/// # Safety
/// `process` is an open process handle owned by the caller, not used after this.
#[expect(unsafe_code, reason = "waits on and closes a process handle")]
pub unsafe fn wait_and_close(process: HANDLE) -> Result<Option<u32>, InstallError> {
    // SAFETY: the caller's handle is open
    let finished = unsafe { wait_for_helper(process, HELPER_WAIT_MS) };
    let code = match finished {
        // SAFETY: the helper has ended, and the handle is still open
        Ok(true) => Ok(Some(unsafe { exit_code(process) })),
        Ok(false) => Ok(None),
        Err(err) => {
            tracing::error!(target: "timtapper::update", error = %err.0, "the elevated update couldn't be followed");
            Err(err)
        }
    };
    // SAFETY: as above; the handle is not used after this
    unsafe { CloseHandle(process) };
    code
}

/// The helper's exit code, once it has ended; 1 when the API doesn't give one (a failure, as before).
///
/// # Safety
/// `process` is a process handle this thread may query, and it has ended.
#[expect(
    unsafe_code,
    reason = "GetExitCodeProcess on the helper's process handle, which the caller owns"
)]
unsafe fn exit_code(process: HANDLE) -> u32 {
    let mut code = 1u32;
    // SAFETY: the caller's contract; `code` is written through a valid pointer
    unsafe { GetExitCodeProcess(process, &raw mut code) };
    code
}

#[cfg(test)]
mod tests {
    use std::os::windows::io::AsRawHandle;
    use std::process::Command;

    use super::{read_wait, wait_for_helper};

    const WAIT_FAILED: u32 = 0xFFFF_FFFF;

    #[test]
    fn a_wait_that_ends_or_times_out_is_read_as_such() {
        assert!(read_wait(0, 0).expect("ended"));
        assert!(!read_wait(258, 0).expect("timed out"));
    }

    #[test]
    fn a_failed_wait_is_an_error_with_windows_code_not_a_timeout() {
        let error = read_wait(WAIT_FAILED, 6).expect_err("a failed wait is an error");
        assert_eq!(
            error.0,
            "waiting for the update with administrator rights failed (error 6)"
        );
    }

    #[test]
    #[expect(unsafe_code, reason = "a real wait on a handle that is not a process")]
    fn a_null_handle_is_a_failed_wait_not_a_helper_too_slow() {
        // SAFETY: a null handle is what the wait must refuse; nothing is closed or read through it
        let outcome = unsafe { wait_for_helper(std::ptr::null_mut(), 0) };
        assert!(outcome.is_err(), "a null handle can't be waited for: {outcome:?}");
    }

    #[test]
    #[expect(unsafe_code, reason = "the wait is the code under test, on a child process's handle")]
    fn a_wait_gives_up_on_a_running_process_and_ends_once_it_has_ended() {
        let mut child = Command::new("ping")
            .args(["-n", "60", "127.0.0.1"])
            .stdout(std::process::Stdio::null())
            .spawn()
            .expect("ping starts");
        let handle = child.as_raw_handle();
        // SAFETY: the child's handle, open until the wait's end
        let running = unsafe { wait_for_helper(handle, 100) };
        assert!(
            matches!(running, Ok(false)),
            "a running process is given up on: {running:?}"
        );
        child.kill().expect("the child is killed");
        child.wait().expect("the child is reaped");
        // SAFETY: as above, and the child has ended
        let ended = unsafe { wait_for_helper(handle, 10_000) };
        assert!(matches!(ended, Ok(true)), "an ended process is waited for: {ended:?}");
    }
}
