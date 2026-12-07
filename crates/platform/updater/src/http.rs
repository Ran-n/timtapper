/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 02:05:28.178589
+ Revised: 	2026/12/07 00:27:45.247409
*/

//! The updater's one HTTP client: HTTPS only (except against a debug build's local test server), 10 s to connect,
//! 30 s for a whole check, capped answers, `User-Agent: Timtapper/<version>` and nothing else that identifies anyone;
//! errors become short reasons without a URL or header.

use std::io::Read;
use std::time::Duration;

use ureq::Agent;

use crate::release::ReleaseError;
use crate::target::VERSION;

/// The cap on a `.b3` or `.minisig` file.
pub const PROOF_CAP: u64 = 1 << 10;
const CONNECT: Duration = Duration::from_secs(10);
const WHOLE_CHECK: Duration = Duration::from_secs(30);

/// Which connections a client makes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transport {
    /// HTTPS only: every real source.
    HttpsOnly,
    /// Plain HTTP too: a debug build's local test server only.
    AllowHttp,
}

/// The one HTTP client: timeouts, caps, the user agent, HTTPS only (unless testing).
#[derive(Clone)]
pub struct Http {
    agent: Agent,
}

impl Http {
    /// A client for `transport`.
    #[must_use]
    pub fn new(transport: Transport) -> Self {
        let config = Agent::config_builder()
            .https_only(transport == Transport::HttpsOnly)
            .http_status_as_error(false)
            .timeout_connect(Some(CONNECT))
            .timeout_global(Some(WHOLE_CHECK))
            .user_agent(format!("Timtapper/{VERSION}"))
            .build();
        Self { agent: config.into() }
    }

    /// The client the real sources use, or a debug build's test one (see [`crate::source::HttpSource::both`]).
    #[must_use]
    pub fn for_releases() -> Self {
        crate::source::endpoints().2
    }

    /// The body of `url` as text, at most `cap` bytes.
    ///
    /// # Errors
    /// [`ReleaseError`] with a short reason: network, status, size.
    pub fn text(&self, url: &str, accept: &str, cap: u64) -> Result<String, ReleaseError> {
        let mut answer = self.get(url, accept)?;
        let mut body = Vec::new();
        answer
            .body_mut()
            .as_reader()
            .take(cap + 1)
            .read_to_end(&mut body)
            .map_err(|e| ReleaseError::Network(io_reason(&e)))?;
        if body.len() as u64 > cap {
            return Err(ReleaseError::TooLarge);
        }
        String::from_utf8(body).map_err(|_| ReleaseError::Unreadable("not text".into()))
    }

    /// The answer to a GET of `url`, once it is a 200.
    ///
    /// # Errors
    /// [`ReleaseError`] with a short reason.
    pub fn get(&self, url: &str, accept: &str) -> Result<ureq::http::Response<ureq::Body>, ReleaseError> {
        let answer = self
            .agent
            .get(url)
            .header("Accept", accept)
            .call()
            .map_err(|e| ReleaseError::Network(reason(&e)))?;
        match answer.status().as_u16() {
            200 => Ok(answer),
            status => Err(ReleaseError::Status(status)),
        }
    }

    /// A GET for a long download: no whole-request limit, but `idle` without data stops it.
    ///
    /// # Errors
    /// [`ReleaseError`] with a short reason.
    pub fn download(&self, url: &str, idle: Duration) -> Result<ureq::http::Response<ureq::Body>, ReleaseError> {
        let answer = self
            .agent
            .get(url)
            .header("Accept", "application/octet-stream")
            .config()
            .timeout_global(None)
            .timeout_per_read(Some(idle))
            .build()
            .call()
            .map_err(|e| ReleaseError::Network(reason(&e)))?;
        match answer.status().as_u16() {
            200 => Ok(answer),
            status => Err(ReleaseError::Status(status)),
        }
    }
}

/// A short reason for a failed request: no URL, no header.
#[must_use]
pub fn reason(error: &ureq::Error) -> String {
    match error {
        ureq::Error::Timeout(_) => "the request timed out".into(),
        ureq::Error::HostNotFound => "the server couldn't be found".into(),
        ureq::Error::RequireHttpsOnly(_) => "the server didn't use HTTPS".into(),
        ureq::Error::Tls(_) | ureq::Error::Rustls(_) => "the secure connection failed".into(),
        ureq::Error::BodyExceedsLimit(_) => "the answer was too large".into(),
        ureq::Error::Io(e) => io_reason(e),
        _ => "the connection failed".into(),
    }
}

fn io_reason(error: &std::io::Error) -> String {
    match error.kind() {
        std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock => "the request timed out".into(),
        _ => "the connection failed".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_request_is_named_without_its_url() {
        let cases = [
            (ureq::Error::Timeout(ureq::Timeout::Global), "the request timed out"),
            (ureq::Error::HostNotFound, "the server couldn't be found"),
            (
                ureq::Error::RequireHttpsOnly("http://example.test/secret".into()),
                "the server didn't use HTTPS",
            ),
            (ureq::Error::BodyExceedsLimit(10), "the answer was too large"),
            (
                ureq::Error::Io(std::io::ErrorKind::TimedOut.into()),
                "the request timed out",
            ),
            (
                ureq::Error::Io(std::io::ErrorKind::WouldBlock.into()),
                "the request timed out",
            ),
            (
                ureq::Error::Io(std::io::ErrorKind::ConnectionReset.into()),
                "the connection failed",
            ),
            (ureq::Error::ConnectionFailed, "the connection failed"),
        ];
        for (error, said) in cases {
            assert_eq!(reason(&error), said, "{error}");
        }
    }
}
