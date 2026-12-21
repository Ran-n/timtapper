/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:49:40.637568
+ Revised: 	2026/12/21 13:49:40.637568
*/

//! One GET to TCG+: the call through the pacer, the headers, the answer read and its refusals told apart.

use reqwest::StatusCode;
use serde_json::Value;

use crate::{
    client::{BODY_CAP, LOG, TIMEOUT, TcgPlus},
    error::TcgPlusError,
    time,
};
use timtapper_bounded_body::{BodyError, read_capped};

/// The query of a call: name and value pairs, in the order they are sent. Values are never logged.
pub(crate) type Query<'a> = &'a [(&'a str, String)];

impl TcgPlus {
    /// The `success` part of TCG+'s answer to `GET path?query`, through the pacer.
    pub(crate) async fn get(&self, path: &str, query: Query<'_>) -> Result<Value, TcgPlusError> {
        self.pacer.turn(self.send(path, query)).await
    }

    async fn send(&self, path: &str, query: Query<'_>) -> Result<Value, TcgPlusError> {
        let url = self.url(path, query)?;
        let started = time::mark();
        tracing::debug!(target: LOG, path, "TCG+ call");
        let response = self
            .http
            .get(url)
            .header("X-Authentication", self.token())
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
        let answer = bytes.and_then(|bytes| answer_of(status, &bytes));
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
