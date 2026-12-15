/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 02:05:28.091214
+ Revised: 	2026/12/15 12:49:59.039770
*/

//! Where releases are asked for: GitHub, then GitLab, each a [`ReleaseSource`] (tests use fakes), over the one HTTP
//! client. Requests carry only the URL, `Accept` and `User-Agent: Timtapper/<version>`: nothing that identifies the
//! person ([`Http`]).

use crate::http::{Http, Transport};
use crate::release::{Release, ReleaseError, parse_github, parse_gitlab};

/// The repository on both forges.
pub const REPOSITORY: &str = "Ran-n/timtapper";
/// GitHub's latest-release endpoint.
pub const GITHUB_LATEST: &str = "https://api.github.com/repos/Ran-n/timtapper/releases/latest";
/// GitLab's latest-release endpoint (it answers with a redirect to the numbered release).
pub const GITLAB_LATEST: &str = "https://gitlab.com/api/v4/projects/Ran-n%2Ftimtapper/releases/permalink/latest";
/// The cap on a release answer.
pub const RELEASE_CAP: u64 = 1 << 20;

/// Something that knows the latest release.
pub trait ReleaseSource: Send + Sync {
    /// Its name in messages ("GitHub").
    fn name(&self) -> &str;
    /// The latest published release.
    ///
    /// # Errors
    /// [`ReleaseError`] with the short reason the check failed.
    fn latest(&self) -> Result<Release, ReleaseError>;
}

/// The two forges' answers, which differ.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Forge {
    /// GitHub's releases API.
    GitHub,
    /// GitLab's releases API.
    GitLab,
}

/// A forge reached over HTTP.
pub struct HttpSource {
    forge: Forge,
    url: String,
    http: Http,
}

impl HttpSource {
    /// A source asking `url` in `forge`'s format, over `http`.
    #[must_use]
    pub fn new(forge: Forge, url: impl Into<String>, http: Http) -> Self {
        Self {
            forge,
            url: url.into(),
            http,
        }
    }

    /// The real sources, GitHub first; a debug build's `TIMTAPPER_UPDATE_SOURCES=<github>|<gitlab>` points them at a
    /// test server (plain HTTP allowed), read at run time, else as the build was compiled with it (an Android app
    /// gets no environment).
    #[must_use]
    pub fn both() -> Vec<Box<dyn ReleaseSource>> {
        let (github, gitlab, http) = endpoints();
        vec![
            Box::new(Self {
                forge: Forge::GitHub,
                url: github,
                http: http.clone(),
            }),
            Box::new(Self {
                forge: Forge::GitLab,
                url: gitlab,
                http,
            }),
        ]
    }
}

/// The address a driven build (feature `test-driver`) asks for updates: this machine's port 1, closed, so a check
/// fails as an offline one does and nothing leaves the machine.
const DRIVEN_BASE: &str = "http://127.0.0.1:1";

/// The two endpoints and the client for them. A test's own fixture sources win; a driven build without them asks
/// [`DRIVEN_BASE`]; any other build asks the real forges.
pub(crate) fn endpoints() -> (String, String, Http) {
    if let Some((github, gitlab)) = fixture_sources() {
        return (github, gitlab, Http::new(Transport::AllowHttp));
    }
    if cfg!(feature = "test-driver") {
        tracing::info!("driven build: update checks are at {DRIVEN_BASE} (closed), no other address is asked");
        return (DRIVEN_BASE.into(), DRIVEN_BASE.into(), Http::new(Transport::AllowHttp));
    }
    (
        GITHUB_LATEST.into(),
        GITLAB_LATEST.into(),
        Http::new(Transport::HttpsOnly),
    )
}

/// A debug build's `TIMTAPPER_UPDATE_SOURCES` (read at run time, else as compiled in), when it names two addresses.
#[cfg(debug_assertions)]
fn fixture_sources() -> Option<(String, String)> {
    std::env::var("TIMTAPPER_UPDATE_SOURCES")
        .ok()
        .or_else(|| option_env!("TIMTAPPER_UPDATE_SOURCES").map(str::to_owned))
        .and_then(|v| v.split_once('|').map(|(a, b)| (a.to_owned(), b.to_owned())))
}

/// A release build never reads the fixture variables.
#[cfg(not(debug_assertions))]
fn fixture_sources() -> Option<(String, String)> {
    None
}

impl ReleaseSource for HttpSource {
    fn name(&self) -> &str {
        match self.forge {
            Forge::GitHub => "GitHub",
            Forge::GitLab => "GitLab",
        }
    }

    fn latest(&self) -> Result<Release, ReleaseError> {
        let accept = match self.forge {
            Forge::GitHub => "application/vnd.github+json",
            Forge::GitLab => "application/json",
        };
        let answer = self.http.text(&self.url, accept, RELEASE_CAP)?;
        match self.forge {
            Forge::GitHub => parse_github(&answer),
            Forge::GitLab => parse_gitlab(&answer),
        }
    }
}

#[cfg(all(test, feature = "test-driver", debug_assertions))]
mod tests {
    #[test]
    fn a_driven_build_asks_only_the_closed_local_address() {
        let (github, gitlab, _) = super::endpoints();
        assert!(github.starts_with(super::DRIVEN_BASE) && gitlab.starts_with(super::DRIVEN_BASE));
    }
}
