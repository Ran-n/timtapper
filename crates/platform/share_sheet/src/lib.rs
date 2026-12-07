/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:35:25.908398
+ Revised: 	2026/12/07 00:55:35.718865
*/

//! Handing a file to the person, as the Python app's `share/deliver.py` does: Android's share sheet; on Windows a
//! "save as" dialog (Windows has no file share sheet the app can reach); on the web the browser's download.

#[cfg(target_os = "android")]
mod android;
#[cfg(feature = "test-driver")]
mod recorded;
#[cfg(target_arch = "wasm32")]
mod web;
#[cfg(target_os = "windows")]
mod windows;

/// What became of the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delivery {
    /// The share sheet opened with it.
    Shared,
    /// It was saved (or downloaded).
    Saved,
    /// The person closed the dialog.
    Cancelled,
}

/// The file couldn't be handed over.
#[derive(Debug, thiserror::Error)]
#[error("could not share {name}: {reason}")]
pub struct ShareError {
    /// The file's name.
    pub name: String,
    /// What went wrong.
    pub reason: String,
}

#[cfg(feature = "test-driver")]
pub use recorded::{Handover, real, set_handover, shared, shared_bytes};

/// A file to hand over.
pub struct SharedFile<'a> {
    /// Its name, e.g. `timtapper-sunday-locals.png`.
    pub name: &'a str,
    /// Its MIME type, e.g. `image/png`.
    pub mime: &'a str,
    /// Its bytes.
    pub bytes: &'a [u8],
}

/// Hand `file` to the person the way this platform does.
///
/// # Errors
/// [`ShareError`] when the platform refused or the file couldn't be written.
pub async fn deliver(file: SharedFile<'_>) -> Result<Delivery, ShareError> {
    let delivered = if recording() {
        record(&file);
        Ok(Delivery::Saved)
    } else {
        platform_deliver(&file).await
    };
    match &delivered {
        // the file's name comes from the event's: never logged
        Ok(how) => tracing::info!(mime = file.mime, bytes = file.bytes.len(), ?how, "file delivered"),
        Err(err) => tracing::error!(mime = file.mime, reason = %err.reason, "file not delivered"),
    }
    delivered
}

/// Whether this share is recorded for the tests: a driven build's, unless a test turned the real one back on.
fn recording() -> bool {
    #[cfg(feature = "test-driver")]
    return !recorded::real();
    #[cfg(not(feature = "test-driver"))]
    false
}

/// A driven build's share: recorded for the tests.
fn record(file: &SharedFile<'_>) {
    #[cfg(feature = "test-driver")]
    recorded::record(file.name, file.bytes);
    #[cfg(not(feature = "test-driver"))]
    let _ = file;
}

#[cfg(target_os = "android")]
#[expect(
    clippy::unused_async,
    reason = "one signature on every target; the Windows dialog is awaited"
)]
async fn platform_deliver(file: &SharedFile<'_>) -> Result<Delivery, ShareError> {
    android::share(file)
}

#[cfg(target_arch = "wasm32")]
#[expect(
    clippy::unused_async,
    reason = "one signature on every target; the Windows dialog is awaited"
)]
async fn platform_deliver(file: &SharedFile<'_>) -> Result<Delivery, ShareError> {
    web::download(file)
}

#[cfg(target_os = "windows")]
async fn platform_deliver(file: &SharedFile<'_>) -> Result<Delivery, ShareError> {
    windows::save_as(file).await
}

#[cfg(not(any(target_os = "android", target_os = "windows", target_arch = "wasm32")))]
#[expect(
    clippy::unused_async,
    reason = "one signature on every target; the Windows dialog is awaited"
)]
async fn platform_deliver(file: &SharedFile<'_>) -> Result<Delivery, ShareError> {
    Err(ShareError {
        name: file.name.into(),
        reason: "sharing isn't supported on this platform yet".into(),
    })
}

/// A [`ShareError`] for `file` with `reason`.
#[cfg(any(target_os = "android", target_os = "windows", target_arch = "wasm32"))]
fn failed(file: &SharedFile<'_>, reason: impl std::fmt::Display) -> ShareError {
    ShareError {
        name: file.name.into(),
        reason: reason.to_string(),
    }
}
