/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:20.681164
+ Revised: 	2026/12/05 21:44:41.092170
*/

//! Where the catalogue comes from: [`CatalogSource`], and [`HttpSource`], which asks optcgapi.com and Limitless
//! TCG over HTTP (reqwest: rustls on native targets, the browser's `fetch` on the web).

use std::{collections::BTreeSet, future::Future};

use serde_json::Value;
use timtapper_catalog::{
    CatalogError, LeaderRecord, limitless,
    optcgapi::{self, CARD_LISTS, SOURCE_LISTS},
};

/// Everything a catalogue update downloads.
pub trait CatalogSource {
    /// Every leader in both card lists. Fails when a list can't be fetched or holds no leader.
    fn leaders(&self) -> impl Future<Output = Result<Vec<LeaderRecord>, CatalogError>>;
    /// The ids of every released set and starter deck. Fails when a list can't be fetched or holds none.
    fn sources(&self) -> impl Future<Output = Result<BTreeSet<String>, CatalogError>>;
    /// Set code to English release day. Fails when the page can't be fetched or dates none.
    fn release_dates(&self) -> impl Future<Output = Result<std::collections::BTreeMap<String, String>, CatalogError>>;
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
}

impl Default for Endpoints {
    fn default() -> Self {
        Self {
            api: optcgapi::BASE_URL.to_owned(),
            sets_page: limitless::SETS_URL.to_owned(),
            image: optcgapi::image_url("{code}"),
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
    /// A source asking `endpoints` directly.
    ///
    /// # Errors
    /// [`CatalogError::Network`] when the HTTP client can't be built (no TLS roots).
    pub fn new(endpoints: Endpoints) -> Result<Self, CatalogError> {
        Self::build(reqwest::Client::builder(), endpoints)
    }

    /// A source asking `endpoints` through the SOCKS proxy `proxy` (`socks5h://127.0.0.1:9050`: names resolved by
    /// the proxy, so nothing leaves from this machine's address).
    ///
    /// # Errors
    /// [`CatalogError::Network`] for a proxy URL reqwest refuses.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn through_proxy(endpoints: Endpoints, proxy: &str) -> Result<Self, CatalogError> {
        let proxy = reqwest::Proxy::all(proxy).map_err(|e| CatalogError::Network(e.to_string()))?;
        Self::build(reqwest::Client::builder().proxy(proxy), endpoints)
    }

    fn build(builder: reqwest::ClientBuilder, endpoints: Endpoints) -> Result<Self, CatalogError> {
        let client = builder.build().map_err(|e| CatalogError::Network(e.to_string()))?;
        Ok(Self { client, endpoints })
    }

    async fn get(&self, url: &str, timeout_secs: u64) -> Result<reqwest::Response, CatalogError> {
        tracing::info!(url, "fetching");
        let request = self.client.get(url);
        #[cfg(not(target_arch = "wasm32"))]
        let request = request.timeout(std::time::Duration::from_secs(timeout_secs));
        #[cfg(target_arch = "wasm32")]
        let _ = timeout_secs; // the browser applies its own
        let response = request.send().await.and_then(reqwest::Response::error_for_status);
        response.map_err(|e| {
            tracing::warn!(url, error = %e, "download failed");
            CatalogError::Network(e.to_string())
        })
    }

    async fn list(&self, endpoint: &str) -> Result<Vec<Value>, CatalogError> {
        let url = format!("{}/{endpoint}/", self.endpoints.api);
        let payload: Value = self
            .get(&url, optcgapi::LIST_TIMEOUT_SECS)
            .await?
            .json()
            .await
            .map_err(|e| CatalogError::Invalid(format!("{endpoint}: {e}")))?;
        match payload {
            Value::Array(items) => Ok(items),
            other => Err(CatalogError::Invalid(format!(
                "{endpoint}: expected a list, got {}",
                kind(&other)
            ))),
        }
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
        let html = self
            .get(&self.endpoints.sets_page, optcgapi::LIST_TIMEOUT_SECS)
            .await?
            .text()
            .await
            .map_err(|e| CatalogError::Network(e.to_string()))?;
        let releases = limitless::parse_release_dates(&html);
        if releases.is_empty() {
            return Err(CatalogError::Invalid("no release dates found in the set list".into()));
        }
        tracing::info!(count = releases.len(), "read set release dates");
        Ok(releases)
    }

    async fn card_image(&self, code: &str) -> Result<Vec<u8>, CatalogError> {
        let url = self.endpoints.image.replace("{code}", code);
        let response = self.get(&url, optcgapi::IMAGE_TIMEOUT_SECS).await?;
        let bytes = response
            .bytes()
            .await
            .map_err(|e| CatalogError::Network(format!("{code}: {e}")))?;
        Ok(bytes.to_vec())
    }
}
