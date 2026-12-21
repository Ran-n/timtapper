/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:49:40.941751
+ Revised: 	2026/12/21 13:49:40.941751
*/

//! Waiting and timing on both targets: a timer thread on native, the browser's own timer on the web (where
//! `std::time::Instant` panics).

use std::time::Duration;

use crate::error::TcgPlusError;

/// Waits for `duration`.
///
/// # Errors
/// [`TcgPlusError::Network`] when no timer can be started (the wait is never skipped silently).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) async fn pause(duration: Duration) -> Result<(), TcgPlusError> {
    let (done, waited) = futures_channel::oneshot::channel::<()>();
    std::thread::Builder::new()
        .name("tcg-plus-pause".into())
        .spawn(move || {
            std::thread::sleep(duration);
            // nothing to tell when the waiting call has gone away
            let _ = done.send(());
        })
        .map_err(|e| TcgPlusError::Network(format!("no timer for the pause: {e}")))?;
    waited
        .await
        .map_err(|_| TcgPlusError::Network("the pause ended early".into()))
}

/// Waits for `duration` with the browser's timer.
///
/// # Errors
/// [`TcgPlusError::Network`] when there is no window or the browser refuses the timer.
#[cfg(target_arch = "wasm32")]
pub(crate) async fn pause(duration: Duration) -> Result<(), TcgPlusError> {
    use wasm_bindgen::JsValue;

    let window = web_sys::window().ok_or_else(|| TcgPlusError::Network("no browser window to pause in".into()))?;
    let millis = i32::try_from(duration.as_millis()).unwrap_or(i32::MAX);
    let timer = js_sys::Promise::new(&mut |resolve, reject| {
        if let Err(error) = window.set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, millis) {
            // the timer never starts: the wait fails with the browser's own reason (rejecting can't fail itself)
            let _ = reject.call1(&JsValue::NULL, &error);
        }
    });
    wasm_bindgen_futures::JsFuture::from(timer)
        .await
        .map(|_| ())
        .map_err(|e| TcgPlusError::Network(format!("the pause failed: {e:?}")))
}

/// A point in time to measure a call from.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Copy)]
pub(crate) struct Mark(std::time::Instant);

/// Now, to measure from.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn mark() -> Mark {
    Mark(std::time::Instant::now())
}

/// Milliseconds since `mark`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn millis_since(mark: Mark) -> f64 {
    mark.0.elapsed().as_secs_f64() * 1000.0
}

/// A point in time to measure a call from (the browser's clock, milliseconds since 1970).
#[cfg(target_arch = "wasm32")]
#[derive(Clone, Copy)]
pub(crate) struct Mark(f64);

/// Now, to measure from.
#[cfg(target_arch = "wasm32")]
pub(crate) fn mark() -> Mark {
    Mark(js_sys::Date::now())
}

/// Milliseconds since `mark`.
#[cfg(target_arch = "wasm32")]
pub(crate) fn millis_since(mark: Mark) -> f64 {
    js_sys::Date::now() - mark.0
}
