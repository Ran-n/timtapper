/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:43:39.555717
+ Revised: 	2026/12/21 17:09:43.792526
*/

//! System notifications: a Windows toast (`WinRT`, under timtapper's app id), an Android notification on the "Live events"
//! channel (through the activity, `packaging/android/LiveNotifier.kt`), and nothing on the web, which answers
//! [`NotifyError::Unsupported`]. Every failure is returned and logged here; the text is never logged, since it carries
//! the names of the people at the table.

mod policy;

#[cfg(target_os = "android")]
mod android;
#[cfg(not(any(windows, target_os = "android")))]
mod other;
#[cfg(windows)]
mod shortcut;
#[cfg(windows)]
mod toast;

#[cfg(target_os = "android")]
use android as platform;
#[cfg(not(any(windows, target_os = "android")))]
use other as platform;
#[cfg(windows)]
use toast as platform;

pub use policy::{Access, Identity, Permission, Switch, access_from};

/// A notification could not be shown or asked for.
#[derive(Debug, thiserror::Error)]
pub enum NotifyError {
    /// This platform has no system notifications (the web).
    #[error("system notifications are not available on this platform")]
    Unsupported,
    /// The platform refused or failed; the text says why.
    #[error("the system notification failed: {0}")]
    Failed(String),
}

/// Shows a system notification titled `title` with `body`, on the channel named `channel` where the platform has
/// channels (Android). The caller logs a failure; the text is never logged.
///
/// # Errors
/// [`NotifyError::Unsupported`] on the web; [`NotifyError::Failed`] when the platform refuses (no permission, notifications
/// turned off for the app, or the platform call failed).
pub fn notify(channel: &str, title: &str, body: &str) -> Result<(), NotifyError> {
    platform::show(Identity::Timtapper, channel, title, body)
}

/// Whether the system lets the app show notifications now.
#[must_use]
pub fn access() -> Access {
    platform::access()
}

/// Asks the system for the permission to show notifications, where it has one (Android 13 and later).
///
/// # Errors
/// [`NotifyError::Failed`] when the request could not be made.
pub fn request_permission() -> Result<(), NotifyError> {
    platform::request_permission()
}

/// The identity a Windows test uses (its own app id, with its popups suppressed), `pub` for the integration test.
#[cfg(windows)]
#[doc(hidden)]
pub fn show_as_test(channel: &str, title: &str, body: &str) -> Result<(), NotifyError> {
    platform::show(Identity::Test, channel, title, body)
}

/// Removes the test identity's toasts from the Windows history and its shortcut, `pub` for the integration test.
#[cfg(windows)]
#[doc(hidden)]
pub fn clear_test_state() -> Result<(), NotifyError> {
    toast::clear(Identity::Test)
}
