/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:49:40.747064
+ Revised: 	2026/12/21 16:42:15.853619
*/

//! The base address, the proxy and the HTTP client, checked before any call is made.

use crate::error::TcgPlusError;

/// Which base addresses a client may call. The release rule is `Https`; a driven build (feature `test-driver`) may
/// call only this machine's own address over plain HTTP (its fake TCG+ server); this crate's tests may use any
/// `http://` or `https://` address (feature `plain-http-tests`, which nothing else turns on).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BasePolicy {
    /// `https://` only: the release build, and the real TCG+.
    Https,
    /// `http://127.0.0.1` (any port) only: the driven build's fake TCG+ server.
    Loopback,
    /// `http://` or `https://` to any host: this crate's own tests.
    AnyWeb,
}

/// Which build is being compiled, for its base policy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Build {
    /// A release: TCG+ over https only.
    Release,
    /// The driven build (feature `test-driver`): the fake TCG+ server on this machine only.
    TestDriver,
    /// This crate's own tests (feature `plain-http-tests`): plain HTTP to localhost, or any https.
    PlainHttpTests,
}

/// The policy of the build being compiled.
#[must_use]
pub const fn build_policy() -> BasePolicy {
    policy_for(if cfg!(feature = "plain-http-tests") {
        Build::PlainHttpTests
    } else if cfg!(feature = "test-driver") {
        Build::TestDriver
    } else {
        Build::Release
    })
}

/// The policy of `build`: this crate's tests win over the driven build, and a release is `Https` only.
#[must_use]
pub const fn policy_for(build: Build) -> BasePolicy {
    match build {
        Build::Release => BasePolicy::Https,
        Build::TestDriver => BasePolicy::Loopback,
        Build::PlainHttpTests => BasePolicy::AnyWeb,
    }
}

/// The base URL checked against `policy`: it must parse, and loses its trailing slashes. The host is compared exactly
/// (`http://127.0.0.1.example.com` is not loopback).
pub(crate) fn checked_base(base: &str, policy: BasePolicy) -> Result<String, TcgPlusError> {
    let trimmed = base.trim_end_matches('/');
    if allowed(trimmed, policy) {
        return Ok(trimmed.to_owned());
    }
    Err(TcgPlusError::Network(format!(
        "{base:?} isn't an address this build may call ({policy:?}): the sign-in token is only sent over https"
    )))
}

fn allowed(base: &str, policy: BasePolicy) -> bool {
    let Ok(url) = reqwest::Url::parse(base) else {
        return false;
    };
    match policy {
        BasePolicy::Https => url.scheme() == "https",
        BasePolicy::Loopback => url.scheme() == "http" && url.host_str() == Some("127.0.0.1"),
        BasePolicy::AnyWeb => matches!(url.scheme(), "http" | "https"),
    }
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

#[cfg(test)]
mod tests {
    use super::{BasePolicy, Build, checked_base, policy_for};

    #[test]
    fn a_release_client_refuses_plain_http_even_to_this_machine() {
        let release = policy_for(Build::Release);
        assert_eq!(release, BasePolicy::Https);
        assert!(checked_base("http://127.0.0.1:1", release).is_err());
        assert!(checked_base("http://localhost:8080", release).is_err());
        assert!(checked_base("https://api.bandai-tcg-plus.com", release).is_ok());
    }

    #[test]
    fn a_driven_build_calls_only_this_machines_own_address() {
        let driven = policy_for(Build::TestDriver);
        assert_eq!(driven, BasePolicy::Loopback);
        assert_eq!(
            checked_base("http://127.0.0.1:1/", driven).as_deref(),
            Ok("http://127.0.0.1:1")
        );
        assert!(checked_base("http://127.0.0.1.example.com", driven).is_err());
        assert!(checked_base("https://127.0.0.1", driven).is_err());
        assert!(checked_base("https://api.bandai-tcg-plus.com", driven).is_err());
        assert!(checked_base("http://lan.example.test:8080", driven).is_err());
    }

    #[test]
    fn this_crates_tests_may_use_plain_http_anywhere() {
        assert_eq!(policy_for(Build::PlainHttpTests), BasePolicy::AnyWeb);
        assert!(checked_base("http://example.test", policy_for(Build::PlainHttpTests)).is_ok());
    }
}
