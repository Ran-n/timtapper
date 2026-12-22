/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:57:48.670449
+ Revised: 	2026/12/22 20:48:38.844016
*/

//! The errors of the sign-in and the secret store, and the texts the screens show for them.

use timtapper_i18n::Translate;

/// Why a sign-in gave no session token.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum SignInError {
    /// The person closed the sign-in window (or pressed Back) before signing in.
    #[error("the sign-in window was closed before the sign-in finished")]
    Cancelled,
    /// The web engine the window runs on is missing (no WebView2 runtime, or no Android web view).
    #[error("the web engine the sign-in window needs is missing")]
    EngineMissing,
    /// The person didn't finish within the time allowed, and the window was stopped.
    #[error("the sign-in took too long and was stopped")]
    TimedOut,
    /// The person chose a sign-in that refuses embedded browsers (Google, Apple) and the window stopped before it.
    #[error("the chosen sign-in refuses embedded browsers")]
    EmbeddedRefused,
    /// This build has no sign-in window (the web build, or a desktop platform without one).
    #[error("signing in to TCG+ isn't available on this platform")]
    Unsupported,
    /// Anything else: the window or its engine failed. The text never holds the token.
    #[error("the sign-in failed: {0}")]
    Failed(String),
}

impl SignInError {
    /// The text the screens show, in the reader's language.
    #[must_use]
    pub fn text(&self, tr: Translate<'_>) -> String {
        match self {
            Self::Cancelled => tr("The sign-in window was closed before the sign-in finished."),
            Self::EngineMissing => tr("The web engine the sign-in window needs is missing."),
            Self::TimedOut => tr("The sign-in took too long and was stopped."),
            Self::EmbeddedRefused => tr(
                "Google and Apple sign-in don't work inside apps. Use your Bandai Namco ID e-mail and password instead.",
            ),
            Self::Unsupported => tr("Signing in to TCG+ isn't available on this platform."),
            Self::Failed(_) => tr("The sign-in failed."),
        }
    }
}

/// The sign-in window's title, in the reader's language.
#[must_use]
pub fn window_title(tr: Translate<'_>) -> String {
    tr("TCG+ sign-in")
}

/// The sign-in window's help line, in the reader's language: what the person does, and that the window closes itself.
#[must_use]
pub fn window_help(tr: Translate<'_>) -> String {
    tr("Sign in with your Bandai Namco ID. This window closes by itself.")
}

/// Why the secret store couldn't keep or give the token.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum VaultError {
    /// This build keeps no secrets (the web build, or a desktop platform without a secret store).
    #[error("secrets aren't kept on this platform")]
    Unsupported,
    /// The OS secret store refused, or a stored secret can't be read. The text never holds the secret.
    #[error("the secret store refused: {0}")]
    Store(String),
}
