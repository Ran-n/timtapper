/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:49:41.092441
+ Revised: 	2026/12/21 13:49:41.092441
*/

//! Why a TCG+ call gave no answer.

/// Why a TCG+ call gave no answer.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TcgPlusError {
    /// TCG+ couldn't be reached (offline, the proxy refused, a timeout, no timer to pace the calls with).
    #[error("TCG+ couldn't be reached: {0}")]
    Network(String),
    /// The session token is no longer accepted: the player signs in again.
    #[error("the TCG+ sign-in has expired")]
    SignedOut,
    /// TCG+ refused the call, with its own message.
    #[error("TCG+ refused: {0}")]
    Refused(String),
    /// TCG+ refused because the player didn't play the event (or the live pairing is over): only the player's own
    /// events can be read.
    #[error("the player didn't play this event")]
    NotPlayed,
    /// TCG+'s firewall or rate limit refused a call. Every later call fails at once until the block is cleared, so
    /// the caller stops instead of hammering TCG+.
    #[error("TCG+ blocked the calls (its firewall or rate limit)")]
    Blocked,
    /// The event is one this client doesn't read yet (a battle royale).
    #[error("TCG+ answers this kind of event in a way the app doesn't read yet: {0}")]
    Unsupported(String),
    /// The answer isn't what the site's script reads.
    #[error("TCG+ answered something unexpected: {0}")]
    Unexpected(String),
}
