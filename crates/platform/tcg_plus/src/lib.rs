/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/13 21:25:55.751938
+ Revised: 	2026/12/15 12:49:58.887017
*/

//! Bandai TCG+ for a signed-in player, read only: their events, an event's current pairing, their rounds and the
//! standings. These are the calls TCG+'s own website makes (`https://www.bandai-tcg-plus.com`, whose script names
//! them; Bounty Board, the user's other app, makes the same kind for entries): every call sends the player's session
//! token in `X-Authentication` and the API version the site asks for (`X-Accept-Version: v1`), and TCG+ answers
//! `{"success": …}` or `{"error": …}`. The token comes from the player signing in on TCG+'s site (TODO 46); it is
//! never logged. The token only ever goes to an `https://` address, and a client can go only through a `socks5h://`
//! proxy (`socks5h://127.0.0.1:9050` for Tor: the proxy resolves the names, so none leaves from this machine).
//! Writing results is a later step (TODO 46).

mod answers;

use std::time::Duration;

use timtapper_bounded_body::{BodyError, read_capped};

pub use answers::{EventSummary, HistoryRound, Opponent, Pairing, Standing};

/// Where TCG+'s API answers.
pub const API_BASE: &str = "https://api.bandai-tcg-plus.com";
/// The longest a call may take, on every target (the browser's `fetch` has no timeout of its own).
const TIMEOUT: Duration = Duration::from_secs(20);
/// The largest answer accepted (the answers are JSON of a few kilobytes to a few hundred).
const BODY_CAP: usize = 4 << 20;
/// The schemes a base URL may use: `https://` only, plus `http://` in this crate's own tests, which serve it from
/// localhost.
const BASE_SCHEMES: &[&str] = if cfg!(feature = "plain-http-tests") {
    &["https://", "http://"]
} else {
    &["https://"]
};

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
    /// TCG+ at `base` (normally [`API_BASE`], an `https://` address) for the player whose session token is `token`,
    /// through `proxy` when given (a `socks5h://` proxy such as `socks5h://127.0.0.1:9050`).
    ///
    /// # Errors
    /// [`TcgPlusError::Network`] for a base that isn't `https://`, a proxy that isn't `socks5h://`, or a client
    /// reqwest refuses.
    pub fn new(base: &str, token: &str, proxy: Option<&str>) -> Result<Self, TcgPlusError> {
        let base = checked_base(base, BASE_SCHEMES)?;
        let client = client(proxy)?
            .build()
            .map_err(|e| TcgPlusError::Network(e.to_string()))?;
        Ok(Self {
            client,
            base,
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
            .timeout(TIMEOUT)
            .send()
            .await
            .map_err(|e| TcgPlusError::Network(e.without_url().to_string()))?;
        let status = response.status();
        if status == reqwest::StatusCode::UNAUTHORIZED {
            return Err(TcgPlusError::SignedOut);
        }
        let bytes = read_capped(response, BODY_CAP).await.map_err(|e| match e {
            BodyError::TooLarge { .. } => TcgPlusError::Unexpected(e.to_string()),
            BodyError::Read(_) => TcgPlusError::Network(e.to_string()),
        })?;
        let body = match serde_json::from_slice::<serde_json::Value>(&bytes) {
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

/// The base URL checked: it must start with one of `schemes`.
fn checked_base(base: &str, schemes: &[&str]) -> Result<String, TcgPlusError> {
    let trimmed = base.trim_end_matches('/');
    if schemes.iter().any(|scheme| trimmed.starts_with(scheme)) {
        return Ok(trimmed.to_owned());
    }
    Err(TcgPlusError::Network(format!(
        "{base:?} isn't an https:// address: the sign-in token is only sent over https"
    )))
}

/// The proxy checked: a `socks5h://` URL, which resolves names on the proxy's side (`socks5://` and `http://` leave
/// the lookups on this machine).
#[cfg(not(target_arch = "wasm32"))]
fn checked_proxy(proxy: &str) -> Result<&str, TcgPlusError> {
    if proxy.starts_with("socks5h://") {
        return Ok(proxy);
    }
    Err(TcgPlusError::Network(format!(
        "{proxy:?} isn't a socks5h:// proxy: socks5:// and http:// proxies leave name lookups on this machine"
    )))
}

/// A client builder with the proxy when given. It follows no redirect: one would carry the session token's header
/// to wherever it points, and TCG+'s API answers in place.
#[cfg(not(target_arch = "wasm32"))]
fn client(proxy: Option<&str>) -> Result<reqwest::ClientBuilder, TcgPlusError> {
    let builder = reqwest::Client::builder().redirect(reqwest::redirect::Policy::none());
    match proxy {
        Some(proxy) => {
            let proxy = reqwest::Proxy::all(checked_proxy(proxy)?).map_err(|e| TcgPlusError::Network(e.to_string()))?;
            Ok(builder.proxy(proxy))
        }
        None => Ok(builder),
    }
}

/// The browser's `fetch` has no proxy to set; a proxy asked for is refused rather than ignored. Nor can this client
/// refuse redirects there: `reqwest`'s redirect policy is native only, and the browser follows a redirect itself, so
/// on the web the session token may be sent to wherever a redirect points (the page's own origin rules still apply,
/// and the app's web build never runs this client; only a test does, against a local server).
#[cfg(target_arch = "wasm32")]
fn client(proxy: Option<&str>) -> Result<reqwest::ClientBuilder, TcgPlusError> {
    match proxy {
        Some(_) => Err(TcgPlusError::Network("a browser can't go through a proxy".into())),
        None => Ok(reqwest::Client::builder()),
    }
}

#[cfg(test)]
mod tests {
    use super::checked_base;
    #[cfg(not(target_arch = "wasm32"))]
    use super::checked_proxy;

    #[test]
    fn the_base_is_https_and_plain_http_only_where_allowed() {
        let https = ["https://"];
        let both = ["https://", "http://"];
        assert_eq!(
            checked_base("https://api.example/", &https).as_deref(),
            Ok("https://api.example")
        );
        assert!(checked_base("http://api.example", &https).is_err());
        assert!(checked_base("ftp://api.example", &both).is_err());
        assert_eq!(
            checked_base("http://127.0.0.1:9", &both).as_deref(),
            Ok("http://127.0.0.1:9")
        );
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn the_proxy_is_socks5h_only() {
        assert!(checked_proxy("socks5h://127.0.0.1:9050").is_ok());
        assert!(checked_proxy("socks5://127.0.0.1:9050").is_err());
        assert!(checked_proxy("http://127.0.0.1:8080").is_err());
        assert!(checked_proxy("not a proxy url").is_err());
    }
}
