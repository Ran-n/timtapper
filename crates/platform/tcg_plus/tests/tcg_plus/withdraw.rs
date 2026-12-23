/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 04:24:33.736018
+ Revised: 	2026/12/23 04:24:33.736018
*/

//! The withdrawal against the local server: the ids it tries in order, the no-route fallback, and a refusal that stops
//! it. No test withdraws from a real entry: the fake answers every DELETE.

use std::collections::HashMap;

use serde_json::json;
use timtapper_tcg_plus::{EventSummary, TcgPlusError, withdraw_targets};

use crate::{
    client,
    server::{Reply, body_of, ok, sent, serve},
};

const WITHDRAW_ENTRY: &str = "/api/user/900/register";
const WITHDRAW_EVENT: &str = "/api/user/42/register";
const NO_ROUTE: &str = r#"{"exception":[{"message":"No routes found for \"/api/user/900/register\"."}]}"#;

#[tokio::test(flavor = "current_thread")]
async fn a_withdrawal_tries_the_entry_then_the_event() {
    let (base, seen) = serve(HashMap::from([
        (
            WITHDRAW_ENTRY,
            Reply {
                status: 404,
                body: NO_ROUTE.into(),
            },
        ),
        (WITHDRAW_EVENT, ok(r#"{"success":{}}"#)),
    ]))
    .await;
    client(&base).withdraw(&[900, 42]).await.expect("withdrawn");
    assert_eq!(sent(&seen, "DELETE").len(), 2);
    let (line, body) = body_of(&seen, "DELETE", 1);
    assert_eq!(line, format!("DELETE {WITHDRAW_EVENT} HTTP/1.1"));
    assert_eq!(body, json!({"cancel_reason": 4}));
}

#[tokio::test(flavor = "current_thread")]
async fn a_withdrawal_with_no_route_for_either_id_says_so() {
    let no_route = || Reply {
        status: 404,
        body: NO_ROUTE.into(),
    };
    let (base, seen) = serve(HashMap::from([
        (WITHDRAW_ENTRY, no_route()),
        (WITHDRAW_EVENT, no_route()),
    ]))
    .await;
    let error = client(&base).withdraw(&[900, 42]).await.expect_err("no route");
    assert!(
        matches!(&error, TcgPlusError::Declined(declined) if declined.no_route()),
        "{error:?}"
    );
    assert_eq!(sent(&seen, "DELETE").len(), 2);
}

#[tokio::test(flavor = "current_thread")]
async fn a_withdrawal_refusal_other_than_no_route_stops_at_once() {
    let reply = Reply {
        status: 400,
        body: json!({"error": {"validations": {"cancel_reason": ["EEEventCancel001"]}}}).to_string(),
    };
    let (base, seen) = serve(HashMap::from([(WITHDRAW_ENTRY, reply)])).await;
    assert!(client(&base).withdraw(&[900, 42]).await.is_err());
    assert_eq!(
        sent(&seen, "DELETE").len(),
        1,
        "the event's id is not tried after a refusal"
    );
}

#[test]
fn the_withdrawal_ids_come_from_the_entered_list() {
    let entries: Vec<EventSummary> = serde_json::from_value(json!([
        {"id": 900, "event_id": 42},
        {"id": 800, "event_id": 7},
    ]))
    .expect("entries");
    assert_eq!(withdraw_targets(42, &entries), [900, 42]);
}
