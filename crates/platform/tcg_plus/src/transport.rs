/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:49:40.637568
+ Revised: 	2026/12/23 04:24:34.540162
*/

//! One GET to TCG+: the call through the pacer, the headers, the answer read and its refusals told apart.

use reqwest::StatusCode;
use serde_json::Value;

use crate::{
    client::{BODY_CAP, LOG, TIMEOUT, TcgPlus},
    error::{Declined, TcgPlusError},
    time,
};
use timtapper_bounded_body::{BodyError, read_capped};

impl Verb<'_> {
    /// The verb's name, for the log (never the body).
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Get | Self::Look => "GET",
            Self::Delete(_) => "DELETE",
            Self::Post(_) => "POST",
        }
    }
}

/// The query of a call: name and value pairs, in the order they are sent. Values are never logged.
pub(crate) type Query<'a> = &'a [(&'a str, String)];

/// One call's path (on the base) and its query.
#[derive(Clone, Copy)]
pub(crate) struct Call<'a> {
    /// The path, from the base.
    pub(crate) path: &'a str,
    /// The query, in order.
    pub(crate) query: Query<'a>,
}

/// Whether a call carries the player's session token. A public call (the event search) carries none, and a 401 on it
/// is never read as an expired sign-in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Auth {
    /// The signed-in player's call: `X-Authentication` with the session token.
    Session,
    /// A call TCG+ answers to anyone (no `X-Authentication`).
    Public,
}

/// The HTTP verb of a call, with the JSON body a write sends.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Verb<'a> {
    /// A read.
    Get,
    /// A read whose refusal keeps its status and codes (a 404 can mean "none here", as the questionnaire's does).
    Look,
    /// A withdrawal, sent once (never retried).
    Delete(&'a Value),
    /// An entry, sent once (never retried).
    Post(&'a Value),
}

impl TcgPlus {
    /// The `success` part of TCG+'s answer to `GET path?query`, through the pacer.
    pub(crate) async fn get(&self, path: &str, query: Query<'_>) -> Result<Value, TcgPlusError> {
        self.pacer
            .turn(self.send(Auth::Session, Verb::Get, Call { path, query }))
            .await
    }

    /// The `success` part of TCG+'s answer to a call without the session token (`GET path?query`), through the pacer.
    pub(crate) async fn get_public(&self, path: &str, query: Query<'_>) -> Result<Value, TcgPlusError> {
        self.pacer
            .turn(self.send(Auth::Public, Verb::Get, Call { path, query }))
            .await
    }

    /// A write (`verb` is a DELETE or a POST) on the session, through the pacer. It is sent once: a failure is returned
    /// as it is, and the caller reads the account again rather than sending the write twice.
    pub(crate) async fn write(&self, verb: Verb<'_>, path: &str, query: Query<'_>) -> Result<Value, TcgPlusError> {
        self.pacer
            .turn(self.send(Auth::Session, verb, Call { path, query }))
            .await
    }

    /// One call, sent once: the caller waits its turn at the pacer and decides what may be repeated (never a write).
    pub(crate) async fn send(&self, auth: Auth, verb: Verb<'_>, call: Call<'_>) -> Result<Value, TcgPlusError> {
        let (path, query) = (call.path, call.query);
        let url = self.url(path, query)?;
        let started = time::mark();
        tracing::debug!(target: LOG, path, verb = verb.name(), "TCG+ call");
        let request = match verb {
            Verb::Get | Verb::Look => self.http.get(url),
            Verb::Delete(body) => self.http.delete(url).json(body),
            Verb::Post(body) => self.http.post(url).json(body),
        };
        let request = match auth {
            Auth::Session => request.header("X-Authentication", self.token()),
            Auth::Public => request,
        };
        let response = request
            .header("X-Accept-Version", "v1")
            .timeout(TIMEOUT)
            .send()
            .await
            .map_err(|e| TcgPlusError::Network(e.without_url().to_string()))?;
        let status = response.status();
        let bytes = read_capped(response, BODY_CAP).await.map_err(|e| match e {
            BodyError::TooLarge { .. } => TcgPlusError::Unexpected(e.to_string()),
            BodyError::Read(_) => TcgPlusError::Network(e.to_string()),
        });
        let answer = bytes.and_then(|bytes| match verb {
            Verb::Get => answer_of(status, &bytes),
            Verb::Look | Verb::Delete(_) | Verb::Post(_) => write_answer_of(status, &bytes),
        });
        let answer = match (auth, answer) {
            (Auth::Public, Err(TcgPlusError::SignedOut)) => Err(TcgPlusError::Refused(format!("HTTP {status}"))),
            (_, answer) => answer,
        };
        let millis = time::millis_since(started);
        match &answer {
            Ok(_) => tracing::debug!(target: LOG, path, %status, millis, "TCG+ answered"),
            Err(error) => tracing::warn!(target: LOG, path, %status, millis, %error, "TCG+ gave no answer"),
        }
        answer
    }

    /// `path` on the base with `query` percent-encoded.
    fn url(&self, path: &str, query: Query<'_>) -> Result<reqwest::Url, TcgPlusError> {
        let mut url =
            reqwest::Url::parse(&format!("{}{path}", self.base)).map_err(|e| TcgPlusError::Network(e.to_string()))?;
        if !query.is_empty() {
            url.query_pairs_mut()
                .extend_pairs(query.iter().map(|(name, value)| (*name, value.as_str())));
        }
        Ok(url)
    }
}

/// The `success` part of an answer with `status` and `body`, or why there is none.
pub(crate) fn answer_of(status: StatusCode, body: &[u8]) -> Result<Value, TcgPlusError> {
    if status == StatusCode::UNAUTHORIZED {
        return Err(TcgPlusError::SignedOut);
    }
    match serde_json::from_slice::<Value>(body) {
        Ok(json) => match json.get("success") {
            Some(success) => Ok(success.clone()),
            None => Err(refusal(status, Some(&json))),
        },
        Err(e) if status.is_success() => Err(TcgPlusError::Unexpected(e.to_string())),
        Err(_) => Err(refusal(status, None)),
    }
}

/// The answer to a write: TCG+'s refusal (an `error` object, or a top-level `exception`) becomes
/// [`TcgPlusError::Declined`], with its codes and fields. A 401, a 429 and a page that isn't JSON are read as for a
/// read (expired, blocked, refused).
pub(crate) fn write_answer_of(status: StatusCode, body: &[u8]) -> Result<Value, TcgPlusError> {
    let json = serde_json::from_slice::<Value>(body).ok();
    let declined = json.as_ref().filter(|json| {
        !status.is_success()
            && status != StatusCode::UNAUTHORIZED
            && status != StatusCode::TOO_MANY_REQUESTS
            && (json.get("error").is_some() || json.get("exception").is_some())
    });
    match declined {
        Some(json) => Err(TcgPlusError::Declined(Declined::of(status.as_u16(), json))),
        None => answer_of(status, body),
    }
}

/// Why TCG+ refused a call: a block for a rate limit, or a firewall's plain page (`403` without JSON); a missing
/// match (`400` with `match_not_found`) as [`TcgPlusError::NotPlayed`]; anything else with TCG+'s own message.
fn refusal(status: StatusCode, json: Option<&Value>) -> TcgPlusError {
    if status == StatusCode::TOO_MANY_REQUESTS || (status == StatusCode::FORBIDDEN && json.is_none()) {
        return TcgPlusError::Blocked;
    }
    let not_played = status == StatusCode::BAD_REQUEST
        && json.is_some_and(|json| json.pointer("/error/validations/match_not_found").is_some());
    if not_played {
        return TcgPlusError::NotPlayed;
    }
    let reason = json
        .and_then(|json| json.get("error"))
        .map_or_else(|| format!("HTTP {status}"), ToString::to_string);
    TcgPlusError::Refused(reason)
}
