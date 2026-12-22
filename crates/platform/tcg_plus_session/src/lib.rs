/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:57:49.345837
+ Revised: 	2026/12/22 19:45:41.070460
*/

//! Bandai TCG+ sign-in and the secret store for its session token (TODO 46, step 6).
//!
//! [`sign_in`] opens TCG+'s site in a sign-in window and returns the session token the site keeps once the person has
//! signed in: a child process of the app on Windows (`WebView2`), a full-screen web view on Android. The window starts
//! with its own, cleared profile, so a different account can sign in. [`TokenVault`] keeps the token in the OS's
//! secret store (Windows Credential Manager, the Android Keystore). Web builds have neither: both answer
//! `Unsupported`, and the screens hide the feature. The token is never logged, and `Debug` hides it.

#[cfg(target_os = "android")]
mod android;
// the answer protocol and the page script are for the two sign-in windows (Windows, Android) and the tests
#[cfg(any(windows, target_os = "android", test))]
mod answer;
mod error;
#[cfg(any(windows, target_os = "android", test))]
mod host;
#[cfg(any(windows, target_os = "android", test))]
mod page;
mod request;
mod store;
mod token;
mod vault;
#[cfg(windows)]
mod win;

pub use error::{SignInError, VaultError, window_help, window_title};
pub use request::{SIGN_IN_TIMEOUT, SignInRequest, Site, TCG_PLUS_HOST, TCG_PLUS_SIGN_IN_URL};
pub use token::{Session, Token};
pub use vault::TokenVault;

/// The log target of this crate's lines (`timtapper::tcg_plus::sign_in`).
pub(crate) const TARGET: &str = "timtapper::tcg_plus::sign_in";

/// The argument that makes the app run as the sign-in window (Windows). The app checks for it first thing in `main`.
pub const CHILD_ARG: &str = "tcg-plus-sign-in";

/// Whether the command line `args` (the program first) asks for the sign-in window instead of the app.
#[must_use]
pub fn is_sign_in_child(args: &[String]) -> bool {
    args.get(1).is_some_and(|arg| arg == CHILD_ARG)
}

/// Runs the sign-in window in this process (Windows): reads its configuration from stdin, answers on stdout, and
/// returns the process's exit code.
#[cfg(windows)]
#[must_use]
pub fn run_sign_in_child() -> i32 {
    win::child::run()
}

/// Signs in to TCG+ in a sign-in window titled `title`, with the help line `help` (both already in the reader's language),
/// filling `remembered_email` into the login when given. Blocks no thread of the caller: the window runs on its own thread and
/// the caller awaits its answer.
///
/// # Errors
/// [`SignInError`]: cancelled, the engine missing, timed out, a refused embedded sign-in, unsupported on this build, or
/// failed.
#[cfg(not(target_arch = "wasm32"))]
pub async fn sign_in(title: String, help: String, remembered_email: Option<String>) -> Result<Session, SignInError> {
    let (done, answer) = futures_channel::oneshot::channel();
    let started = std::thread::Builder::new()
        .name("tcg-plus-sign-in".to_owned())
        .spawn(move || {
            let result =
                SignInRequest::tcg_plus(title, help, remembered_email).and_then(|request| sign_in_with(&request));
            if done.send(result).is_err() {
                tracing::warn!(target: TARGET, "the sign-in's caller left before its answer");
            }
        });
    started.map_err(|error| SignInError::Failed(format!("the sign-in thread didn't start: {error}")))?;
    answer.await.unwrap_or_else(|_| {
        Err(SignInError::Failed(
            "the sign-in thread ended without an answer".to_owned(),
        ))
    })
}

/// The web build has no sign-in window.
///
/// # Errors
/// Always [`SignInError::Unsupported`].
#[cfg(target_arch = "wasm32")]
#[expect(clippy::unused_async, reason = "the same async signature as the other targets")]
pub async fn sign_in(_title: String, _help: String, _remembered_email: Option<String>) -> Result<Session, SignInError> {
    Err(SignInError::Unsupported)
}

/// Signs in with `request` on this thread, blocking until the window answers or the request's timeout passes.
///
/// # Errors
/// [`SignInError`] as for [`sign_in`].
pub fn sign_in_with(request: &SignInRequest) -> Result<Session, SignInError> {
    let result = platform_sign_in(request);
    match &result {
        Ok(_) => tracing::info!(target: TARGET, "sign-in gave a session"),
        Err(SignInError::Cancelled) => tracing::info!(target: TARGET, "sign-in cancelled by the person"),
        Err(SignInError::EmbeddedRefused) => tracing::info!(target: TARGET, "sign-in refused an embedded browser"),
        Err(error) => tracing::warn!(target: TARGET, %error, "sign-in failed"),
    }
    result
}

#[cfg(windows)]
fn platform_sign_in(request: &SignInRequest) -> Result<Session, SignInError> {
    win::parent::sign_in(request)
}

#[cfg(target_os = "android")]
fn platform_sign_in(request: &SignInRequest) -> Result<Session, SignInError> {
    android::sign_in(request)
}

#[cfg(not(any(windows, target_os = "android")))]
fn platform_sign_in(_request: &SignInRequest) -> Result<Session, SignInError> {
    Err(SignInError::Unsupported)
}
