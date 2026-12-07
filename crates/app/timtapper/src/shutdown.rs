/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/07 14:52:54.072042
+ Revised: 	2026/12/07 15:44:07.787220
*/

//! Quitting: on the desktop the window closed (its button, Alt+F4) or the Windows session ending both end tao's
//! event loop, and its last event runs [`run`] before the process exits; restarting into an update runs it too, and
//! on Android so does the activity being destroyed (swiped away in Recents). Background work is told to stop and given
//! [`LIMIT`] to end (`timtapper_lifecycle`), so the process is gone within 2 s.

use std::time::Duration;

/// How long quitting waits for background work: the rest of the 2 s goes to tearing down the window.
pub const LIMIT: Duration = Duration::from_millis(1500);

/// Stops the background work and logs that the app stopped.
pub fn run() {
    let cut_off = timtapper_lifecycle::global().shutdown(LIMIT);
    if cut_off.is_empty() {
        tracing::info!("stopped");
    } else {
        tracing::warn!(?cut_off, "stopped, with work still running");
    }
}

/// Android: `MainActivity.onDestroy` (`packaging/android/MainActivity.kt`) calls this before tao tears its activity
/// down: when the app is swiped away in Recents, or Android destroys the activity itself (the app never finishes it:
/// Back moves it to the background).
#[cfg(target_os = "android")]
#[expect(unsafe_code, reason = "JNI finds a native method only by its unmangled name")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_dioxus_main_MainActivity_stopBackgroundWork(
    _env: *mut std::ffi::c_void,
    _activity: *mut std::ffi::c_void,
) {
    run();
}
