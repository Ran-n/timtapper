/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:23.991820
+ Revised: 	2026/12/05 22:26:55.323239
*/

//! The proxy the builder must fetch through. Card lists and images are third-party data, never fetched from the
//! developer's own address: only a `socks5h://` proxy (Tor, for one) is accepted, because with `socks5h` the proxy
//! also resolves the names, so not even a DNS query leaves from this machine.

/// The environment variable naming the proxy when `--proxy` isn't given.
pub const PROXY_ENV: &str = "TIMTAPPER_PROXY";

/// `proxy` checked: a `socks5h://host:port` URL.
///
/// # Errors
/// What is wrong with it, or that none was given.
pub fn checked(proxy: Option<&str>) -> Result<String, String> {
    let proxy = proxy.map(str::trim).filter(|p| !p.is_empty()).ok_or_else(|| {
        format!(
            "no proxy: the builder fetches only through one. Start Tor and pass --proxy socks5h://127.0.0.1:9050 (or \
             set {PROXY_ENV})"
        )
    })?;
    let Some(rest) = proxy.strip_prefix("socks5h://") else {
        return Err(format!(
            "{proxy:?} is no socks5h:// proxy: socks5:// and http:// proxies leave name lookups on this machine"
        ));
    };
    let (host, port) = rest
        .trim_end_matches('/')
        .rsplit_once(':')
        .ok_or_else(|| format!("{proxy:?} names no port"))?;
    if host.is_empty() || port.parse::<u16>().is_err() {
        return Err(format!("{proxy:?} is no host:port"));
    }
    Ok(proxy.to_owned())
}
