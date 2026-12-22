/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:20.681164
+ Revised: 	2026/12/22 20:00:23.380373
*/

//! Where the catalogue comes from: [`CatalogSource`], and [`HttpSource`], which asks optcgapi.com and Limitless
//! TCG over HTTP (reqwest: rustls on native targets, the browser's `fetch` on the web). Every answer is read under a
//! size cap and every request has a timeout, on both targets.

use std::{collections::BTreeSet, future::Future};

use serde_json::Value;
use timtapper_bounded_body::{BodyError, read_capped};
use timtapper_catalog::{
    CatalogError, LeaderRecord, is_card_code, limitless, official,
    optcgapi::{self, CARD_LISTS, SOURCE_LISTS},
};

/// The largest card list answer accepted (the lists run to a few megabytes).
const LIST_CAP: usize = 64 << 20;
/// The largest set list page accepted.
const PAGE_CAP: usize = 8 << 20;
/// The largest card image accepted.
const IMAGE_CAP: usize = 8 << 20;
/// The most redirects one request follows (natively: the browser's `fetch` applies its own limit on the web).
#[cfg(not(target_arch = "wasm32"))]
const MAX_REDIRECTS: usize = 5;

/// Everything a catalogue update downloads.
pub trait CatalogSource {
    /// Every leader in both card lists. Fails when a list can't be fetched or holds no leader.
    fn leaders(&self) -> impl Future<Output = Result<Vec<LeaderRecord>, CatalogError>>;
    /// The ids of every released set and starter deck. Fails when a list can't be fetched or holds none.
    fn sources(&self) -> impl Future<Output = Result<BTreeSet<String>, CatalogError>>;
    /// Set code to English release day. Fails when the page can't be fetched or dates none.
    fn release_dates(&self) -> impl Future<Output = Result<std::collections::BTreeMap<String, String>, CatalogError>>;
    /// Timtapper's own list of released leaders the card lists may lack ([`timtapper_catalog::official`]).
    fn official(&self) -> impl Future<Output = Result<Vec<LeaderRecord>, CatalogError>>;
    /// The finished portrait (WebP) of `code`, a leader of [`Self::official`].
    fn official_portrait(&self, code: &str) -> impl Future<Output = Result<Vec<u8>, CatalogError>>;
    /// Card `code`'s image bytes.
    fn card_image(&self, code: &str) -> impl Future<Output = Result<Vec<u8>, CatalogError>>;
}

/// The addresses [`HttpSource`] asks: the real sites, or a test server.
#[derive(Debug, Clone)]
pub struct Endpoints {
    /// The card API's root, without a final `/` (`https://optcgapi.com/api`).
    pub api: String,
    /// Limitless TCG's set list.
    pub sets_page: String,
    /// Card image URL with `{code}` for the card code.
    pub image: String,
    /// Timtapper's own leader list.
    pub official: String,
    /// The portrait of a leader in it, with `{code}` for the card code.
    pub official_portrait: String,
}

impl Default for Endpoints {
    fn default() -> Self {
        Self {
            api: optcgapi::BASE_URL.to_owned(),
            sets_page: limitless::SETS_URL.to_owned(),
            image: optcgapi::image_url("{code}"),
            official: official::LIST_URL.to_owned(),
            official_portrait: official::PORTRAIT_URL.to_owned(),
        }
    }
}

/// [`CatalogSource`] over HTTP.
#[derive(Debug, Clone)]
pub struct HttpSource {
    client: reqwest::Client,
    endpoints: Endpoints,
}

impl HttpSource {
    /// A source asking `endpoints` directly, over HTTPS only: a plain-HTTP address fails, and so does a redirect to
    /// one (the client built by the app's secure builder, which also caps the redirects).
    ///
    /// # Errors
    /// [`CatalogError::Network`] when the HTTP client can't be built (no TLS roots).
    pub fn new(endpoints: Endpoints) -> Result<Self, CatalogError> {
        Self::build(secure_builder(), endpoints)
    }

    /// A source asking a local test server, plain HTTP included. The app never uses it: [`Self::new`] is HTTPS only.
    ///
    /// # Errors
    /// [`CatalogError::Network`] when the HTTP client can't be built (no TLS roots).
    #[doc(hidden)]
    pub fn for_local_server(endpoints: Endpoints) -> Result<Self, CatalogError> {
        Self::build(reqwest::Client::builder(), endpoints)
    }

    /// A source asking `endpoints` through the SOCKS proxy `proxy` (`socks5h://127.0.0.1:9050`: names resolved by
    /// the proxy, so nothing leaves from this machine's address). Like [`Self::new`], it asks over HTTPS only, and
    /// follows only HTTPS redirects.
    ///
    /// # Errors
    /// [`CatalogError::Network`] for a proxy URL reqwest refuses.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn through_proxy(endpoints: Endpoints, proxy: &str) -> Result<Self, CatalogError> {
        let proxy = reqwest::Proxy::all(proxy).map_err(|e| CatalogError::Network(e.to_string()))?;
        Self::build(secure_builder().proxy(proxy), endpoints)
    }

    fn build(builder: reqwest::ClientBuilder, endpoints: Endpoints) -> Result<Self, CatalogError> {
        let client = builder.build().map_err(|e| CatalogError::Network(e.to_string()))?;
        Ok(Self { client, endpoints })
    }

    /// Asks `url` for an answer, giving up after `timeout_secs` (the browser's `fetch` has no timeout of its own).
    async fn get(&self, url: &str, timeout_secs: u64) -> Result<reqwest::Response, CatalogError> {
        tracing::info!(url, "fetching");
        let request = self
            .client
            .get(url)
            .timeout(std::time::Duration::from_secs(timeout_secs));
        let response = request.send().await.and_then(reqwest::Response::error_for_status);
        response.map_err(|e| {
            tracing::warn!(url, error = %e, "download failed");
            CatalogError::Network(e.to_string())
        })
    }

    /// The picture at `template` with `code` in it.
    async fn picture(&self, template: &str, code: &str) -> Result<Vec<u8>, CatalogError> {
        // the code goes into the URL: only a card code (`OP01-001`) may
        if !is_card_code(code) {
            return Err(CatalogError::Invalid(format!("not a card code: {code:?}")));
        }
        let url = template.replace("{code}", code);
        let response = self.get(&url, optcgapi::IMAGE_TIMEOUT_SECS).await?;
        read_capped(response, IMAGE_CAP).await.map_err(|e| body_error(code, &e))
    }

    /// The text of the HTML page at `url` (redirects followed), for the builder's reading of a card list. A page over
    /// the size cap or not UTF-8 is an error, never a cut-off text.
    ///
    /// # Errors
    /// [`CatalogError`] when the page can't be fetched, is too large or isn't UTF-8.
    pub async fn text_page(&self, url: &str) -> Result<String, CatalogError> {
        let response = self.get(url, optcgapi::LIST_TIMEOUT_SECS).await?;
        let body = read_capped(response, PAGE_CAP).await.map_err(|e| body_error(url, &e))?;
        String::from_utf8(body).map_err(|e| CatalogError::Invalid(format!("{url}: not text ({e})")))
    }

    async fn list(&self, endpoint: &str) -> Result<Vec<Value>, CatalogError> {
        let url = format!("{}/{endpoint}/", self.endpoints.api);
        let response = self.get(&url, optcgapi::LIST_TIMEOUT_SECS).await?;
        let body = read_capped(response, LIST_CAP)
            .await
            .map_err(|e| body_error(endpoint, &e))?;
        let payload: Value =
            serde_json::from_slice(&body).map_err(|e| CatalogError::Invalid(format!("{endpoint}: {e}")))?;
        match payload {
            Value::Array(items) => Ok(items),
            other => Err(CatalogError::Invalid(format!(
                "{endpoint}: expected a list, got {}",
                kind(&other)
            ))),
        }
    }
}

/// A body that couldn't be read, as the catalogue's error.
fn body_error(what: &str, error: &BodyError) -> CatalogError {
    match error {
        BodyError::TooLarge { .. } => CatalogError::Invalid(format!("{what}: {error}")),
        BodyError::Read(_) => CatalogError::Network(format!("{what}: {error}")),
    }
}

fn kind(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "a flag",
        Value::Number(_) => "a number",
        Value::String(_) => "text",
        Value::Array(_) => "a list",
        Value::Object(_) => "an object",
    }
}

/// The app's client builder: HTTPS only, and a redirect is followed only to HTTPS, at most [`MAX_REDIRECTS`] times.
#[cfg(not(target_arch = "wasm32"))]
fn secure_builder() -> reqwest::ClientBuilder {
    reqwest::Client::builder()
        .https_only(true)
        .redirect(reqwest::redirect::Policy::custom(follow_https))
}

/// The browser's `fetch` makes the requests on the web and has no builder options for either rule.
#[cfg(target_arch = "wasm32")]
fn secure_builder() -> reqwest::ClientBuilder {
    reqwest::Client::builder()
}

/// Follows a redirect to HTTPS only, and only while under [`MAX_REDIRECTS`]; anything else is an error.
#[cfg(not(target_arch = "wasm32"))]
fn follow_https(attempt: reqwest::redirect::Attempt<'_>) -> reqwest::redirect::Action {
    if attempt.previous().len() >= MAX_REDIRECTS {
        attempt.error("too many redirects")
    } else if attempt.url().scheme() != "https" {
        attempt.error("a redirect to a plain HTTP address is refused")
    } else {
        attempt.follow()
    }
}

impl CatalogSource for HttpSource {
    async fn leaders(&self) -> Result<Vec<LeaderRecord>, CatalogError> {
        let mut cards = Vec::new();
        for endpoint in CARD_LISTS {
            cards.extend(self.list(endpoint).await?);
        }
        let leaders = optcgapi::parse_leaders(&cards);
        if leaders.is_empty() {
            return Err(CatalogError::Invalid(
                "no leaders found in the downloaded card lists".into(),
            ));
        }
        tracing::info!(count = leaders.len(), "downloaded leaders");
        Ok(leaders)
    }

    async fn sources(&self) -> Result<BTreeSet<String>, CatalogError> {
        let mut ids = BTreeSet::new();
        for (endpoint, key) in SOURCE_LISTS {
            ids.extend(optcgapi::parse_sources(&self.list(endpoint).await?, key));
        }
        if ids.is_empty() {
            return Err(CatalogError::Invalid("no sets found in the set lists".into()));
        }
        Ok(ids)
    }

    async fn release_dates(&self) -> Result<std::collections::BTreeMap<String, String>, CatalogError> {
        let response = self.get(&self.endpoints.sets_page, optcgapi::LIST_TIMEOUT_SECS).await?;
        let body = read_capped(response, PAGE_CAP)
            .await
            .map_err(|e| body_error("the set list", &e))?;
        let html = String::from_utf8_lossy(&body);
        let releases = limitless::parse_release_dates(&html);
        if releases.is_empty() {
            return Err(CatalogError::Invalid("no release dates found in the set list".into()));
        }
        tracing::info!(count = releases.len(), "read set release dates");
        Ok(releases)
    }

    async fn official(&self) -> Result<Vec<LeaderRecord>, CatalogError> {
        let response = self.get(&self.endpoints.official, optcgapi::LIST_TIMEOUT_SECS).await?;
        let body = read_capped(response, PAGE_CAP)
            .await
            .map_err(|e| body_error("the official leaders", &e))?;
        official::parse(&String::from_utf8_lossy(&body)).map_err(CatalogError::Invalid)
    }

    async fn official_portrait(&self, code: &str) -> Result<Vec<u8>, CatalogError> {
        self.picture(&self.endpoints.official_portrait, code).await
    }

    async fn card_image(&self, code: &str) -> Result<Vec<u8>, CatalogError> {
        self.picture(&self.endpoints.image, code).await
    }
}
