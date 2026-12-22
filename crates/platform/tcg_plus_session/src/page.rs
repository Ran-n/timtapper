/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:57:50.598222
+ Revised: 	2026/12/22 20:48:38.916224
*/

//! What the sign-in window reads and does on TCG+'s pages and the login page: the session token TCG+ keeps in its
//! local storage, the login button's address on TCG+ (the login opens on another host), and the e-mail the person
//! types on the login page (kept only when they chose to remember it). The scripts are plain JavaScript templates;
//! every value put into one is JSON-quoted.

#[cfg(any(windows, test))]
use serde::Deserialize;
use serde_json::json;

#[cfg(any(windows, test))]
use crate::token::Token;

/// TCG+'s local-storage entry that holds the player's session token.
pub const TOKEN_KEY: &str = "userToken";

/// The e-mail field of the login page, by its type or its name or id (the login form's own markup is not known).
const EMAIL_FIELD: &str = r#"'input[type="email"], input[name*="mail" i], input[id*="mail" i]'"#;

/// What one look at the window's page found (the Windows window reads it; Android reads the same JSON in Kotlin).
/// Each part is filled only where it may be read: the token and the login button on TCG+'s host, the e-mail elsewhere.
#[cfg(any(windows, test))]
#[derive(Debug, Default, Deserialize, PartialEq, Eq)]
pub struct Observed {
    /// The session token, on TCG+'s host only.
    #[serde(default)]
    pub token: Option<String>,
    /// The address of the login button (an `https` link to another host), on TCG+'s host only.
    #[serde(default)]
    pub login: Option<String>,
    /// The e-mail the person typed on the login page, when it has one.
    #[serde(default)]
    pub email: Option<String>,
}

#[cfg(any(windows, test))]
impl Observed {
    /// The observation of a script result (the JSON object the engine hands back), with empty values dropped. A result
    /// that doesn't parse is `None`, and is never logged (it may hold the token).
    #[must_use]
    pub fn parse(result: &str) -> Option<Self> {
        let raw: Self = serde_json::from_str(result).ok()?;
        Some(Self {
            token: raw.token.filter(|value| !value.is_empty()),
            login: raw.login.filter(|value| !value.is_empty()),
            email: raw.email.filter(|value| !value.is_empty()),
        })
    }

    /// The session token seen, if any.
    #[must_use]
    #[cfg(any(windows, test))]
    pub fn token(&self) -> Option<Token> {
        self.token.clone().map(Token::new)
    }
}

/// The script that looks at the page: on `host` it reads the token and the login button's address; elsewhere it reads
/// the e-mail field. `host` is JSON-quoted, never pasted in raw.
#[must_use]
pub fn observe_script(host: &str) -> String {
    OBSERVE
        .replace("__HOST__", &json!(host).to_string())
        .replace("__KEY__", &json!(TOKEN_KEY).to_string())
        .replace("__EMAIL_FIELD__", EMAIL_FIELD)
}

/// The script that fills the login page's e-mail field with `email`, once and only when the field is empty and the
/// page is not TCG+'s. The value is set the way the page's own script sets it, so the form sees the change.
#[must_use]
pub fn fill_email_script(host: &str, email: &str) -> String {
    FILL.replace("__HOST__", &json!(host).to_string())
        .replace("__EMAIL__", &json!(email).to_string())
        .replace("__EMAIL_FIELD__", EMAIL_FIELD)
}

const OBSERVE: &str = r#"(() => {
  const out = { token: null, login: null, email: null };
  if (location.host === __HOST__) {
    out.token = localStorage.getItem(__KEY__) || null;
    const link = document.querySelector(".btn-area a.btn-primary[href]");
    if (link && link.protocol === "https:" && link.host !== location.host) out.login = link.href;
  } else {
    const field = document.querySelector(__EMAIL_FIELD__);
    out.email = field && field.value ? field.value : null;
  }
  return out;
})()"#;

const FILL: &str = r#"(() => {
  if (location.host === __HOST__) return false;
  const field = document.querySelector(__EMAIL_FIELD__);
  if (!field || field.value) return false;
  const set = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value").set;
  set.call(field, __EMAIL__);
  field.dispatchEvent(new Event("input", { bubbles: true }));
  field.dispatchEvent(new Event("change", { bubbles: true }));
  return true;
})()"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn observe_script_reads_the_token_only_on_the_given_host() {
        let script = observe_script("www.bandai-tcg-plus.com");
        assert!(
            script.contains(r#"location.host === "www.bandai-tcg-plus.com""#),
            "{script}"
        );
        assert!(script.contains(r#"localStorage.getItem("userToken")"#), "{script}");
        assert!(script.contains(r"link.host !== location.host"), "{script}");
        assert!(!script.contains("__"), "every placeholder is filled: {script}");
    }

    #[test]
    fn a_host_with_quotes_is_quoted_not_pasted() {
        let script = observe_script(r#"a"b\c"#);
        assert!(script.contains(r#""a\"b\\c""#), "{script}");
    }

    #[test]
    fn fill_script_carries_the_address_quoted_and_fills_only_off_site() {
        let script = fill_email_script("www.bandai-tcg-plus.com", r#"fan"x@example.test"#);
        assert!(script.contains(r#""fan\"x@example.test""#), "{script}");
        assert!(
            script.contains(r#"if (location.host === "www.bandai-tcg-plus.com") return false"#),
            "{script}"
        );
        assert!(!script.contains("__"), "every placeholder is filled: {script}");
    }

    #[test]
    fn observed_takes_only_non_empty_values() {
        let seen = Observed::parse(r#"{"token":"abc","login":"","email":null}"#).expect("parses");
        assert_eq!(seen.token(), Some(Token::new("abc".into())));
        assert_eq!(seen.login, None);
        assert_eq!(seen.email, None);
        let empty = Observed::parse(r#"{"token":"","login":null,"email":"a@b.test"}"#).expect("parses");
        assert_eq!(empty.token(), None);
        assert_eq!(empty.email.as_deref(), Some("a@b.test"));
    }

    #[test]
    fn observed_refuses_what_is_not_an_observation() {
        assert_eq!(Observed::parse("null"), None);
        assert_eq!(Observed::parse("42"), None);
        assert_eq!(Observed::parse("not json"), None);
    }
}
