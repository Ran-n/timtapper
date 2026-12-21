/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:57:50.598222
+ Revised: 	2026/12/21 14:43:17.595346
*/

//! What the sign-in window reads on TCG+'s pages: the session token TCG+ keeps in its local storage, and the host
//! of a web address the way `location.host` reads it (the host, and the port unless it is the scheme's default).

use serde_json::json;

#[cfg(any(windows, test))]
use crate::token::Token;

/// TCG+'s local-storage entry that holds the player's session token.
pub const TOKEN_KEY: &str = "userToken";

/// The script that reads the token, evaluated on the window's page: `null` unless the page is on `host`, so the
/// token is never read from another site. `host` is JSON-quoted, never pasted in raw.
#[must_use]
pub fn token_read_script(host: &str) -> String {
    format!(
        "(() => location.host === {} ? localStorage.getItem({}) : null)()",
        json!(host),
        json!(TOKEN_KEY)
    )
}

/// The token in a script result (the JSON the engine hands back): `None` for `null`, an empty value or anything
/// that isn't a string. A result that doesn't parse is `None` too, and is never logged (it may hold the token).
#[must_use]
#[cfg(any(windows, test))]
pub fn parse_read(result: &str) -> Option<Token> {
    serde_json::from_str::<Option<String>>(result)
        .ok()
        .flatten()
        .filter(|token| !token.is_empty())
        .map(Token::new)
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
    fn script_reads_the_token_on_the_given_host_only() {
        let script = token_read_script("www.bandai-tcg-plus.com");
        assert!(
            script.contains(r#"location.host === "www.bandai-tcg-plus.com""#),
            "{script}"
        );
        assert!(script.contains(r#"localStorage.getItem("userToken")"#), "{script}");
        assert!(script.contains(": null"), "{script}");
    }

    #[test]
    fn a_host_with_quotes_is_quoted_not_pasted() {
        let script = token_read_script(r#"a"b\c"#);
        assert!(script.contains(r#""a\"b\\c""#), "{script}");
    }

    #[test]
    fn parse_read_takes_only_a_non_empty_string() {
        assert_eq!(parse_read(r#""abc""#), Some(Token::new("abc".into())));
        assert_eq!(parse_read("null"), None);
        assert_eq!(parse_read(r#""""#), None);
        assert_eq!(parse_read("42"), None);
        assert_eq!(parse_read("not json"), None);
    }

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
}
