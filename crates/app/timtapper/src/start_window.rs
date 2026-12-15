/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/13 14:14:26.321724
+ Revised: 	2026/12/15 12:49:58.246801
*/

//! How the desktop window starts. Dioxus builds it hidden and shows it once the webview has loaded, which brings it
//! to the front as Windows brings a program the person just started; but the page's first frame comes a moment
//! later, so the window showed white, then empty. On Windows it is now cloaked when it is built (DWM keeps it off the
//! screen while WebView2 paints it) and uncloaked once the page has painted, so it comes to the front as before and
//! its first frame on screen is the app. (Kept hidden and shown only after the first frame instead, it opened behind
//! the window in front.) A driven build that keeps its window cloaked handles it itself (`driver`).

use std::sync::Arc;
#[cfg(windows)]
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(windows)]
use std::time::Duration;

use dioxus::desktop::tao::window::Window;
use dioxus::prelude::*;

use crate::launch::Start;

#[cfg(all(test, windows))]
mod tests;

/// Whether the window is cloaked until the page's first frame.
#[cfg(windows)]
static CLOAKED: AtomicBool = AtomicBool::new(false);

/// The longest the window stays cloaked, whether or not the page has painted (a page that never mounts must not keep
/// it off the screen and out of Alt-Tab). Eight seconds: a cold WebView2 on a slow disk takes longer than the 3 s
/// this was, and a window shown before its first frame is the white flash this avoids; the release starts in
/// 0.6 s on the test machine, so eight seconds is more than ten times that.
#[cfg(windows)]
const FALLBACK: Duration = Duration::from_secs(8);
/// How often the fallback checks whether quitting has begun, so it never holds the process open.
#[cfg(windows)]
const CANCEL_POLL: Duration = Duration::from_millis(50);
/// The pause before the one retry of an uncloak that DWM refused.
#[cfg(windows)]
const RETRY_PAUSE: Duration = Duration::from_millis(100);

/// The page's wait for its first painted frame, at most 400 ms (a frame that never comes must not keep the window
/// off the screen).
#[cfg(windows)]
const FIRST_FRAME: &str = "await Promise.race([new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r))), \
    new Promise(r => setTimeout(r, 400))]); return true;";

/// Runs once the window is built, before Dioxus shows it: on Windows, when `start` shows it, cloaks it.
pub fn on_built(start: Start) -> impl FnMut(Arc<Window>, &mut VirtualDom) + 'static {
    move |window, _| {
        #[cfg(windows)]
        if start.visible {
            use dioxus::desktop::tao::platform::windows::WindowExtWindows;
            let hwnd = window.hwnd();
            match cloak(hwnd, Cloak::On) {
                Ok(()) => {
                    CLOAKED.store(true, Ordering::Relaxed);
                    arm_fallback(hwnd);
                }
                Err(result) => tracing::warn!(result, "the window could not be cloaked: shown as it paints"),
            }
        }
        #[cfg(not(windows))]
        let _ = (window, start);
    }
}

/// Uncloaks the window once the page has painted its first frame. Nothing when it isn't cloaked.
pub fn use_reveal_when_painted() {
    #[cfg(windows)]
    use_effect(|| {
        if CLOAKED.load(Ordering::Relaxed) {
            spawn(reveal_when_painted());
        }
    });
}

/// Claims the one reveal: true for the first caller only, so the page's signal and the timer can both ask.
#[cfg(windows)]
fn claim_reveal(cloaked: &AtomicBool) -> bool {
    cloaked.swap(false, Ordering::SeqCst)
}

/// Starts the fallback: [`FALLBACK`] after the cloak, `hwnd` is uncloaked whether or not the page ever paints (a
/// page that never mounts must not leave the window off the screen and out of Alt-Tab while the process runs). A
/// thread, not the page, so nothing the page does can stop it. It is registered with the lifecycle, so quitting
/// ends it at once and it shows nothing on a window that is closing.
#[cfg(windows)]
fn arm_fallback(hwnd: isize) {
    let timer = std::thread::Builder::new()
        .name("timtapper-reveal-timer".into())
        .spawn(move || {
            let cancel = Arc::new(AtomicBool::new(false));
            let _task = timtapper_lifecycle::global().register("window reveal timer", Arc::clone(&cancel));
            if wait_unless_cancelled(&cancel, FALLBACK) {
                reveal(hwnd, "the page did not paint in time");
            }
        });
    if let Err(err) = timer {
        tracing::error!(%err, "no reveal timer: showing the window now");
        reveal(hwnd, "no reveal timer");
    }
}

/// Sleeps for `total` unless `cancel` is raised first; whether the whole time passed.
#[cfg(windows)]
fn wait_unless_cancelled(cancel: &AtomicBool, total: Duration) -> bool {
    let deadline = std::time::Instant::now() + total;
    while !cancel.load(Ordering::SeqCst) {
        let left = deadline.saturating_duration_since(std::time::Instant::now());
        if left.is_zero() {
            return true;
        }
        std::thread::sleep(left.min(CANCEL_POLL));
    }
    false
}

/// Runs `attempt`; if it fails, once more after [`RETRY_PAUSE`]. The last failure is the result.
#[cfg(windows)]
fn retry_once<E>(mut attempt: impl FnMut() -> Result<(), E>) -> Result<(), E> {
    attempt().or_else(|_| {
        std::thread::sleep(RETRY_PAUSE);
        attempt()
    })
}

/// Waits for the page's first painted frame, then uncloaks the window (the fallback does so if it never comes).
#[cfg(windows)]
async fn reveal_when_painted() {
    use dioxus::desktop::tao::platform::windows::WindowExtWindows;
    let hwnd = dioxus::desktop::window().window.hwnd();
    match document::eval(FIRST_FRAME).await {
        Ok(_) => reveal(hwnd, "the page painted"),
        Err(err) => {
            tracing::warn!(%err, "no first-frame signal: showing the window now");
            reveal(hwnd, "no first-frame signal");
        }
    }
}

/// Uncloaks `hwnd` if it is still cloaked, logging why it was shown.
#[cfg(windows)]
fn reveal(hwnd: isize, why: &str) {
    if !claim_reveal(&CLOAKED) {
        return;
    }
    tracing::info!(why, "showing the window");
    if let Err(result) = retry_once(|| cloak(hwnd, Cloak::Off)) {
        tracing::error!(
            result,
            "the window could not be uncloaked, even after a retry: it stays hidden"
        );
    }
}

/// Whether a window is kept off the screen.
#[cfg(windows)]
#[derive(Clone, Copy)]
enum Cloak {
    On = 1,
    Off = 0,
}

/// Cloaks or uncloaks this process's window `hwnd`; the HRESULT on failure.
#[cfg(windows)]
fn cloak(hwnd: isize, state: Cloak) -> Result<(), i32> {
    use windows_sys::Win32::Graphics::Dwm::{DWMWA_CLOAK, DwmSetWindowAttribute};
    let value = state as i32;
    #[expect(
        unsafe_code,
        reason = "DwmSetWindowAttribute reads 4 bytes from a live i32 for this process's own window"
    )]
    // SAFETY: `hwnd` is this process's live window, the pointer is to a local i32 whose size is passed alongside
    let result = unsafe { DwmSetWindowAttribute(hwnd as _, DWMWA_CLOAK as u32, std::ptr::from_ref(&value).cast(), 4) };
    if result == 0 { Ok(()) } else { Err(result) }
}
