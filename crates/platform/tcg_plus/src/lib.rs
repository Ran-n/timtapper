/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/13 21:25:55.751938
+ Revised: 	2026/12/14 19:30:31.094573
*/

//! Bandai TCG+ for a signed-in player, read only: their events, an event's current pairing, their rounds and the
//! standings. These are the calls TCG+'s own website makes (`https://www.bandai-tcg-plus.com`, whose script names
//! them; Bounty Board, the user's other app, makes the same kind for entries): every call sends the player's session
//! token in `X-Authentication` and the API version the site asks for (`X-Accept-Version: v1`), and TCG+ answers
//! `{"success": …}` or `{"error": …}`. The token comes from the player signing in on TCG+'s site (TODO 46); it is
//! never logged. A client can go through a SOCKS proxy (`socks5h://127.0.0.1:9050` for Tor). Writing results is a
//! later step (TODO 46).

mod answers;

#[cfg(not(target_arch = "wasm32"))]
use std::time::Duration;

pub use answers::{EventSummary, HistoryRound, Opponent, Pairing, Standing};

/// Where TCG+'s API answers.
pub const API_BASE: &str = "https://api.bandai-tcg-plus.com";
#[cfg(not(target_arch = "wasm32"))]
const TIMEOUT: Duration = Duration::from_secs(20);

/// Why a TCG+ call gave no answer.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum TcgPlusError {
    /// TCG+ couldn't be reached (offline, the proxy refused, a timeout).
    #[error("TCG+ couldn't be reached: {0}")]
    Network(String),
    /// The session token is no longer accepted: the player signs in again.
    #[error("the TCG+ sign-in has expired")]
    SignedOut,
    /// TCG+ refused the call, with its own message.
    #[error("TCG+ refused: {0}")]
    Refused(String),
    /// The answer isn't what the site's script reads.
    #[error("TCG+ answered something unexpected: {0}")]
    Unexpected(String),
}

/// A signed-in player's way into TCG+. Its `Debug` leaves the session token out.
#[derive(Clone)]
pub struct TcgPlus {
    client: reqwest::Client,
    base: String,
    token: String,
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
    /// TCG+ at `base` (normally [`API_BASE`]) for the player whose session token is `token`, through `proxy` when
    /// given (`socks5h://127.0.0.1:9050`: names resolved by the proxy).
    ///
    /// # Errors
    /// [`TcgPlusError::Network`] for a proxy URL or client reqwest refuses.
    pub fn new(base: &str, token: &str, proxy: Option<&str>) -> Result<Self, TcgPlusError> {
        let client = client(proxy)?
            .build()
            .map_err(|e| TcgPlusError::Network(e.to_string()))?;
        Ok(Self {
            client,
            base: base.trim_end_matches('/').to_owned(),
            token: token.to_owned(),
        })
    }

    /// The player's events; `tab` is the list TCG+'s site shows (`1`: entered and coming).
    ///
    /// # Errors
    /// Any [`TcgPlusError`].
    pub async fn my_events(&self, tab: u8) -> Result<Vec<EventSummary>, TcgPlusError> {
        let success = self.get(&format!("/api/user/my/event?selected_tab={tab}")).await?;
        let events = match success.get("events") {
            None | Some(serde_json::Value::Null) => serde_json::Value::Array(Vec::new()),
            Some(events) => events.clone(),
        };
        serde_json::from_value(events).map_err(|e| TcgPlusError::Unexpected(e.to_string()))
    }

    /// The round the player is in at `event`.
    ///
    /// # Errors
    /// Any [`TcgPlusError`].
    pub async fn pairing(&self, event: i64) -> Result<Pairing, TcgPlusError> {
        let success = self.get(&format!("/api/user/pairing/{event}")).await?;
        Pairing::from_answer(success).map_err(|e| TcgPlusError::Unexpected(e.to_string()))
    }

    /// The player's rounds at `event`.
    ///
    /// # Errors
    /// Any [`TcgPlusError`].
    pub async fn history(&self, event: i64) -> Result<Vec<HistoryRound>, TcgPlusError> {
        let success = self.get(&format!("/api/user/event/{event}/history")).await?;
        HistoryRound::from_answer(success).map_err(|e| TcgPlusError::Unexpected(e.to_string()))
    }

    /// The standings of `event`.
    ///
    /// # Errors
    /// Any [`TcgPlusError`].
    pub async fn standings(&self, event: i64) -> Result<Vec<Standing>, TcgPlusError> {
        let success = self.get(&format!("/api/user/event/{event}/standing")).await?;
        Standing::from_answer(success).map_err(|e| TcgPlusError::Unexpected(e.to_string()))
    }

    /// The `success` part of TCG+'s answer to `GET path`.
    async fn get(&self, path: &str) -> Result<serde_json::Value, TcgPlusError> {
        tracing::debug!(path, "TCG+ asked");
        let response = self
            .client
            .get(format!("{}{path}", self.base))
            .header("X-Authentication", &self.token)
            .header("X-Accept-Version", "v1")
            .send()
            .await
            .map_err(|e| TcgPlusError::Network(e.without_url().to_string()))?;
        let status = response.status();
        if status == reqwest::StatusCode::UNAUTHORIZED {
            return Err(TcgPlusError::SignedOut);
        }
        let body = match response.json::<serde_json::Value>().await {
            Ok(body) => body,
            Err(e) if status.is_success() => return Err(TcgPlusError::Unexpected(e.to_string())),
            Err(_) => serde_json::Value::Null,
        };
        if let Some(success) = body.get("success") {
            return Ok(success.clone());
        }
        let reason = body
            .get("error")
            .map_or_else(|| format!("HTTP {status}"), ToString::to_string);
        tracing::warn!(path, %status, "TCG+ refused");
        Err(TcgPlusError::Refused(reason))
    }
}

/// A client builder with the timeout and, when given, the proxy. It follows no redirect: one would carry the session
/// token's header to wherever it points, and TCG+'s API answers in place.
#[cfg(not(target_arch = "wasm32"))]
fn client(proxy: Option<&str>) -> Result<reqwest::ClientBuilder, TcgPlusError> {
    let builder = reqwest::Client::builder()
        .timeout(TIMEOUT)
        .redirect(reqwest::redirect::Policy::none());
    match proxy {
        Some(proxy) => Ok(builder.proxy(reqwest::Proxy::all(proxy).map_err(|e| TcgPlusError::Network(e.to_string()))?)),
        None => Ok(builder),
    }
}

/// The browser's `fetch` has neither a proxy nor a timeout to set; a proxy asked for is refused rather than ignored.
#[cfg(target_arch = "wasm32")]
fn client(proxy: Option<&str>) -> Result<reqwest::ClientBuilder, TcgPlusError> {
    match proxy {
        Some(_) => Err(TcgPlusError::Network("a browser can't go through a proxy".into())),
        None => Ok(reqwest::Client::builder()),
    }
}
