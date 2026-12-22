/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:57:51.811998
+ Revised: 	2026/12/22 20:48:38.954054
*/

//! What a sign-in needs: the site, the window's title and profile, and how long it may take. The production request
//! is [`SignInRequest::tcg_plus`]; the tests build their own (a local site, a hidden window).

use std::path::PathBuf;
use std::time::Duration;

#[cfg(any(windows, test))]
use serde::{Deserialize, Serialize};

use crate::error::SignInError;

/// How long a person may take to sign in before the window is stopped.
pub const SIGN_IN_TIMEOUT: Duration = Duration::from_mins(10);
/// The page the sign-in window opens on: TCG+'s message page, which needs a signed-in player. TCG+ opens its own
/// login over it, and its login button leads to the Bandai Namco ID login (the window follows that button, see
/// `page.rs`). Any TCG+ page would open the login, but this one asks for it at once, so the person lands on the form.
/// TCG+ is a single-page site: an unknown path still answers with its page, so there is no 404 to fall back from.
pub const TCG_PLUS_SIGN_IN_URL: &str = "https://www.bandai-tcg-plus.com/message";
/// TCG+'s host, as `location.host` reads it.
pub const TCG_PLUS_HOST: &str = "www.bandai-tcg-plus.com";

/// The site a sign-in opens and reads the token on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Site {
    /// The page the window opens on.
    pub url: String,
    /// The host the token is read on, as `location.host` reads it (with the port when it isn't the default).
    pub host: String,
}

impl Site {
    /// TCG+'s site.
    #[must_use]
    pub fn tcg_plus() -> Self {
        Self {
            url: TCG_PLUS_SIGN_IN_URL.to_owned(),
            host: TCG_PLUS_HOST.to_owned(),
        }
    }
}

/// One sign-in: what to open, how, and for how long.
#[derive(Debug, Clone)]
pub struct SignInRequest {
    /// The window's title, already in the reader's language.
    pub title: String,
    /// The one-line help under the title (what to do, and that the window closes by itself), in the reader's language.
    pub help: String,
    /// The site to sign in on.
    pub site: Site,
    /// Windows: the folder the window's engine keeps its profile in. Cleared before each sign-in, so a different
    /// account can sign in.
    pub profile: PathBuf,
    /// Windows: the program that runs the sign-in window (the app itself, with the sign-in argument).
    pub program: PathBuf,
    /// Windows, for the tests: the window is hidden, never shown on the desktop.
    pub hidden: bool,
    /// How long the sign-in may take.
    pub timeout: Duration,
    /// The e-mail the person chose to remember, filled into the login page's e-mail field (none when not remembered).
    pub remembered_email: Option<String>,
}

impl SignInRequest {
    /// The production request for TCG+, titled `title` with the help line `help`, filling `remembered_email` into the
    /// login when given.
    ///
    /// # Errors
    /// [`SignInError::Failed`] when the app's own program or data folder can't be found (Windows).
    pub fn tcg_plus(title: String, help: String, remembered_email: Option<String>) -> Result<Self, SignInError> {
        Ok(Self {
            title,
            help,
            site: Site::tcg_plus(),
            profile: profile_folder()?,
            program: program_path()?,
            hidden: false,
            timeout: SIGN_IN_TIMEOUT,
            remembered_email,
        })
    }
}

#[cfg(windows)]
fn profile_folder() -> Result<PathBuf, SignInError> {
    let dir = timtapper_paths::data_dir().map_err(|e| SignInError::Failed(format!("no data folder: {e}")))?;
    Ok(dir.path().join("tcg_plus_sign_in"))
}

#[cfg(not(windows))]
#[expect(
    clippy::unnecessary_wraps,
    reason = "the same signature as the Windows folder lookup"
)]
fn profile_folder() -> Result<PathBuf, SignInError> {
    Ok(PathBuf::new())
}

#[cfg(windows)]
fn program_path() -> Result<PathBuf, SignInError> {
    std::env::current_exe().map_err(|e| SignInError::Failed(format!("the app's program isn't known: {e}")))
}

#[cfg(not(windows))]
#[expect(
    clippy::unnecessary_wraps,
    reason = "the same signature as the Windows program lookup"
)]
fn program_path() -> Result<PathBuf, SignInError> {
    Ok(PathBuf::new())
}

/// What the child window reads from its first stdin line (Windows).
#[cfg(any(windows, test))]
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Config {
    /// The window's title.
    pub title: String,
    /// The help line under the title.
    pub help: String,
    /// The page it opens on.
    pub url: String,
    /// The host the token is read on.
    pub host: String,
    /// The engine's profile folder.
    pub profile: PathBuf,
    /// Whether the window stays hidden.
    pub hidden: bool,
    /// The e-mail to fill into the login page, if remembered.
    pub remembered_email: Option<String>,
}

#[cfg(any(windows, test))]
impl From<&SignInRequest> for Config {
    fn from(request: &SignInRequest) -> Self {
        Self {
            title: request.title.clone(),
            help: request.help.clone(),
            url: request.site.url.clone(),
            host: request.site.host.clone(),
            profile: request.profile.clone(),
            hidden: request.hidden,
            remembered_email: request.remembered_email.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_round_trips_as_one_json_object() {
        let request = SignInRequest {
            title: "TCG+ sign-in".into(),
            help: "Sign in with your Bandai Namco ID.".into(),
            site: Site::tcg_plus(),
            profile: PathBuf::from("p"),
            program: PathBuf::from("x"),
            hidden: true,
            timeout: SIGN_IN_TIMEOUT,
            remembered_email: Some("fan@example.test".into()),
        };
        let config = Config::from(&request);
        let line = serde_json::to_string(&config).expect("encodes");
        assert!(!line.contains('\n'));
        assert_eq!(serde_json::from_str::<Config>(&line).expect("decodes"), config);
    }

    #[test]
    fn the_tcg_plus_site_opens_the_login_route_and_reads_the_token_on_its_host() {
        let site = Site::tcg_plus();
        assert_eq!(site.url, "https://www.bandai-tcg-plus.com/message");
        assert_eq!(site.host, "www.bandai-tcg-plus.com");
        assert_eq!(site.host, TCG_PLUS_HOST);
    }
}
