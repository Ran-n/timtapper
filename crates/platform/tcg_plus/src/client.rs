/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:49:40.541939
+ Revised: 	2026/12/21 13:49:40.541939
*/

//! The client: where TCG+ answers, the player's token (which a refresh can replace), the pacer and the pause.

use std::{
    sync::{Arc, Mutex, PoisonError},
    time::Duration,
};

use crate::{
    error::TcgPlusError,
    net::{checked_base, client},
    pacer::Pacer,
};

/// Where TCG+'s API answers.
pub const API_BASE: &str = "https://api.bandai-tcg-plus.com";
/// The pause between two calls, unless [`TcgPlus::with_pause`] sets another: TCG+'s firewall refuses bursts.
pub const DEFAULT_PAUSE: Duration = Duration::from_secs(2);
/// The longest a call may take, on every target (the browser's `fetch` has no timeout of its own).
pub(crate) const TIMEOUT: Duration = Duration::from_secs(20);
/// The largest answer accepted (the answers are JSON of a few kilobytes to a few hundred).
pub(crate) const BODY_CAP: usize = 4 << 20;
/// One Piece (English) on TCG+.
pub(crate) const GAME_TITLE_ID: u8 = 4;
/// The log target of every line this crate writes.
pub(crate) const LOG: &str = "timtapper::tcg_plus";
/// The schemes a base URL may use: `https://` only, plus `http://` in this crate's own tests, which serve it from
/// localhost.
const BASE_SCHEMES: &[&str] = if cfg!(feature = "plain-http-tests") {
    &["https://", "http://"]
} else {
    &["https://"]
};

/// A signed-in player's way into TCG+, read only. Clones share the token, the pacer and any block. Its `Debug`
/// leaves the session token out.
#[derive(Clone)]
pub struct TcgPlus {
    pub(crate) http: reqwest::Client,
    pub(crate) base: String,
    pub(crate) token: Arc<Mutex<String>>,
    pub(crate) pacer: Arc<Pacer>,
}

impl std::fmt::Debug for TcgPlus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TcgPlus")
            .field("base", &self.base)
            .field("token", &"<hidden>")
            .finish_non_exhaustive()
    }
}

impl TcgPlus {
    /// TCG+ at `base` (normally [`API_BASE`], an `https://` address) for the player whose session token is `token`,
    /// through `proxy` when given (a `socks5h://` proxy such as `socks5h://127.0.0.1:9050`). Calls are paced by
    /// [`DEFAULT_PAUSE`].
    ///
    /// # Errors
    /// [`TcgPlusError::Network`] for a base that isn't `https://`, a proxy that isn't `socks5h://`, or a client
    /// reqwest refuses.
    pub fn new(base: &str, token: &str, proxy: Option<&str>) -> Result<Self, TcgPlusError> {
        Ok(Self {
            http: client(proxy)?,
            base: checked_base(base, BASE_SCHEMES)?,
            token: Arc::new(Mutex::new(token.to_owned())),
            pacer: Arc::new(Pacer::new(DEFAULT_PAUSE)),
        })
    }

    /// The same client, its calls paced `pause` apart (zero for none: tests only, against a local server).
    #[must_use]
    pub fn with_pause(mut self, pause: Duration) -> Self {
        self.pacer = Arc::new(Pacer::new(pause));
        self
    }

    /// The session token now in use: store it, a refresh may have replaced the one given to [`TcgPlus::new`].
    #[must_use]
    pub fn token(&self) -> String {
        self.token.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// Replaces the session token (after a refresh).
    pub(crate) fn store_token(&self, token: String) {
        *self.token.lock().unwrap_or_else(PoisonError::into_inner) = token;
    }

    /// Lets calls go to TCG+ again after one was blocked (a firewall or rate limit). Nothing is retried by itself.
    pub fn clear_block(&self) {
        self.pacer.clear_block();
    }
}
