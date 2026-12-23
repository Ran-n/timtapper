/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 15:07:09.492519
+ Revised: 	2026/12/23 04:24:42.365417
*/

//! Why one event couldn't be imported. The texts are for logs and tests; the screen shows an [`ImportReason`] instead.

use timtapper_events::StoreError;
use timtapper_tcg_import::{ImportReason, MapError};
use timtapper_tcg_plus::TcgPlusError;

/// Why one event couldn't be imported.
#[derive(Debug, thiserror::Error)]
pub enum ImportError {
    /// TCG+ refused the call or couldn't answer.
    #[error("TCG+: {0}")]
    Tcg(#[from] TcgPlusError),
    /// The answers don't give the event a day.
    #[error("mapping: {0}")]
    Map(#[from] MapError),
    /// The store refused the event or failed.
    #[error("store: {0}")]
    Store(#[from] StoreError),
    /// The token or the queue couldn't be saved on this device.
    #[error("couldn't save on this device: {0}")]
    Keep(String),
}

impl ImportError {
    /// Why it failed, as the screen words it: a stop for the run (blocked, signed out, unreachable, not kept), or the
    /// reason the event is skipped. Never the text of the error, which can hold TCG+'s own words.
    #[must_use]
    pub fn reason(&self) -> ImportReason {
        match self {
            Self::Tcg(TcgPlusError::Blocked) => ImportReason::Blocked,
            Self::Tcg(TcgPlusError::SignedOut) => ImportReason::SignedOut,
            Self::Tcg(TcgPlusError::Network(_)) => ImportReason::Network,
            Self::Tcg(TcgPlusError::NotPlayed) => ImportReason::NotPlayed,
            Self::Tcg(TcgPlusError::Unsupported(_)) => ImportReason::Unsupported,
            Self::Tcg(TcgPlusError::Refused(_) | TcgPlusError::Unexpected(_) | TcgPlusError::Declined(_)) => {
                ImportReason::Other
            }
            Self::Map(_) => ImportReason::NoDate,
            Self::Store(StoreError::Refused(_)) => ImportReason::Refused,
            Self::Store(_) | Self::Keep(_) => ImportReason::NotKept,
        }
    }

    /// The kind of failure, for logs: never the text, which can hold names or TCG+'s own words.
    #[must_use]
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Tcg(error) => tcg_kind(error),
            Self::Map(_) => "no_date",
            Self::Store(StoreError::Refused(_)) => "refused",
            Self::Store(_) => "store",
            Self::Keep(_) => "keep",
        }
    }
}

/// The kind of a TCG+ failure.
pub(crate) fn tcg_kind(error: &TcgPlusError) -> &'static str {
    match error {
        TcgPlusError::Network(_) => "network",
        TcgPlusError::SignedOut => "signed_out",
        TcgPlusError::Refused(_) => "refused",
        TcgPlusError::NotPlayed => "not_played",
        TcgPlusError::Blocked => "blocked",
        TcgPlusError::Unsupported(_) => "unsupported",
        TcgPlusError::Unexpected(_) => "unexpected",
        TcgPlusError::Declined(_) => "declined",
    }
}
