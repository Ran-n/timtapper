/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:49:40.747064
+ Revised: 	2026/12/21 13:49:40.747064
*/

//! The base address, the proxy and the HTTP client, checked before any call is made.

use crate::error::TcgPlusError;

/// The base URL checked: it must start with one of `schemes`, and loses its trailing slashes.
pub(crate) fn checked_base(base: &str, schemes: &[&str]) -> Result<String, TcgPlusError> {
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
pub(crate) fn checked_proxy(proxy: &str) -> Result<&str, TcgPlusError> {
    if proxy.starts_with("socks5h://") {
        return Ok(proxy);
    }
    Err(TcgPlusError::Network(format!(
        "{proxy:?} isn't a socks5h:// proxy: socks5:// and http:// proxies leave name lookups on this machine"
    )))
}

/// The User-Agent every native call sends. TCG+'s firewall answers a plain nginx 403 to a call without one, and to one
/// that doesn't start like a browser's (`Timtapper/2.5.1` is refused, `Mozilla/5.0 (…)` passes: checked live on
/// 2026-12-21), so it starts with `Mozilla/5.0` and names the app inside. The browser sets its own on the web.
pub const USER_AGENT: &str = concat!(
    "Mozilla/5.0 (Timtapper/",
    env!("CARGO_PKG_VERSION"),
    "; One Piece match tracker)"
);

/// A client with the proxy when given. It follows no redirect: one would carry the session token's header to wherever
/// it points, and TCG+'s API answers in place.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn client(proxy: Option<&str>) -> Result<reqwest::Client, TcgPlusError> {
    let builder = reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .redirect(reqwest::redirect::Policy::none());
    let builder = match proxy {
        Some(proxy) => {
            let proxy = reqwest::Proxy::all(checked_proxy(proxy)?).map_err(|e| TcgPlusError::Network(e.to_string()))?;
            builder.proxy(proxy)
        }
        None => builder,
    };
    builder.build().map_err(|e| TcgPlusError::Network(e.to_string()))
}

/// The browser's `fetch` has no proxy to set; a proxy asked for is refused rather than ignored. Nor can this client
/// refuse redirects there: `reqwest`'s redirect policy is native only, and the browser follows a redirect itself, so
/// on the web the session token may be sent to wherever a redirect points (the page's own origin rules still apply,
/// and the app's web build never runs this client; only a test does, against a local server).
#[cfg(target_arch = "wasm32")]
pub(crate) fn client(proxy: Option<&str>) -> Result<reqwest::Client, TcgPlusError> {
    if proxy.is_some() {
        return Err(TcgPlusError::Network("a browser can't go through a proxy".into()));
    }
    reqwest::Client::builder()
        .build()
        .map_err(|e| TcgPlusError::Network(e.to_string()))
}
