/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:45:55.949197
+ Revised: 	2026/12/22 19:45:55.949197
*/

//! The hosts of web addresses as the sign-in window reads them (`location.host`), and the hosts whose sign-in is
//! refused in an embedded browser.

/// Hosts whose sign-in refuses an embedded browser (Google answers `disallowed_useragent` to web views): a navigation
/// to one of them ends the sign-in with an explanation instead of a blank page.
pub const REFUSED_HOSTS: &[&str] = &["accounts.google.com", "appleid.apple.com"];

/// Whether a navigation to `host` is one the sign-in refuses (see [`REFUSED_HOSTS`]).
#[must_use]
#[cfg(any(windows, test))]
pub fn is_refused_host(host: &str) -> bool {
    REFUSED_HOSTS.contains(&host)
}

/// The `location.host` of an `http://` or `https://` address: lowercase, without user information, and without the
/// port when it is the scheme's default. `None` for anything that isn't such an address.
#[must_use]
#[cfg(any(windows, test))]
pub fn url_host(url: &str) -> Option<String> {
    let (scheme, rest) = url.split_once("://")?;
    let scheme = scheme.to_ascii_lowercase();
    let default_port = match scheme.as_str() {
        "https" => "443",
        "http" => "80",
        _ => return None,
    };
    let authority = rest.split(['/', '?', '#']).next()?;
    let authority = authority.rsplit_once('@').map_or(authority, |(_, host)| host);
    let (host, port) = split_port(authority)?;
    if host.is_empty() {
        return None;
    }
    let host = host.to_ascii_lowercase();
    match port {
        Some(port) if port != default_port => Some(format!("{host}:{port}")),
        _ => Some(host),
    }
}

/// The host and port of an authority: `[v6]:port`, `host:port` or `host`. `None` for a port that isn't digits.
#[cfg(any(windows, test))]
fn split_port(authority: &str) -> Option<(&str, Option<&str>)> {
    if let Some(end) = authority.strip_prefix('[').and_then(|_| authority.find(']')) {
        let host = &authority[..=end];
        return match &authority[end + 1..] {
            "" => Some((host, None)),
            tail => tail.strip_prefix(':').filter(|p| is_port(p)).map(|p| (host, Some(p))),
        };
    }
    match authority.rsplit_once(':') {
        Some((host, port)) if is_port(port) => Some((host, Some(port))),
        Some(_) => None,
        None => Some((authority, None)),
    }
}

#[cfg(any(windows, test))]
fn is_port(port: &str) -> bool {
    !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_host_matches_location_host() {
        assert_eq!(
            url_host("https://www.bandai-tcg-plus.com/").as_deref(),
            Some("www.bandai-tcg-plus.com")
        );
        assert_eq!(
            url_host("https://WWW.Bandai-TCG-Plus.com:443/x?y#z").as_deref(),
            Some("www.bandai-tcg-plus.com")
        );
        assert_eq!(
            url_host("http://127.0.0.1:8080/page").as_deref(),
            Some("127.0.0.1:8080")
        );
        assert_eq!(url_host("http://example.com:80").as_deref(), Some("example.com"));
        assert_eq!(
            url_host("https://user:pw@host.example/").as_deref(),
            Some("host.example")
        );
        assert_eq!(url_host("https://[::1]:9/").as_deref(), Some("[::1]:9"));
    }

    #[test]
    fn url_host_refuses_what_is_not_a_web_address() {
        assert_eq!(url_host("about:blank"), None);
        assert_eq!(url_host("ftp://x.example/"), None);
        assert_eq!(url_host("https:///path"), None);
        assert_eq!(url_host("https://host:port/"), None);
        assert_eq!(url_host(""), None);
    }

    #[test]
    fn refused_hosts_are_the_google_and_apple_sign_in_hosts() {
        assert!(is_refused_host("accounts.google.com"));
        assert!(is_refused_host("appleid.apple.com"));
        assert!(!is_refused_host("www.bandai-tcg-plus.com"));
        assert!(!is_refused_host("accounts.google.com.example"));
    }
}
