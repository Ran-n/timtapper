/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:49:43.153938
+ Revised: 	2026/12/21 13:49:43.153938
*/

//! Each way a call fails, told apart: a sign-in that expired, a player who didn't play the event, a firewall or rate
//! limit that blocks, an answer that isn't TCG+'s, and a refusal with TCG+'s own message.

use std::collections::HashMap;

use timtapper_tcg_plus::{TcgPlus, TcgPlusError};

use crate::{
    client,
    server::{Reply, ok, serve},
};

const NOT_PLAYED: &str = include_str!("fixtures/match_not_found.json");
const FORBIDDEN_PAGE: &str = include_str!("fixtures/forbidden.html");

fn reply(status: u16, body: &str) -> Reply {
    Reply {
        status,
        body: body.to_owned(),
    }
}

#[tokio::test(flavor = "current_thread")]
async fn an_expired_sign_in_is_signed_out() {
    let (base, _) = serve(HashMap::from([(
        "/api/user/pairing/1",
        reply(401, r#"{"error":{"code":401}}"#),
    )]))
    .await;
    assert_eq!(client(&base).pairing(1).await, Err(TcgPlusError::SignedOut));
}

#[tokio::test(flavor = "current_thread")]
async fn a_match_not_found_is_not_played_for_the_event_and_the_live_pairing() {
    let (base, _) = serve(HashMap::from([
        ("/api/user/event/1/standing", reply(400, NOT_PLAYED)),
        ("/api/user/event/1/history", reply(400, NOT_PLAYED)),
        ("/api/user/pairing/1", reply(400, NOT_PLAYED)),
    ]))
    .await;
    let tcg = client(&base);
    assert_eq!(tcg.standings(1).await.map(|_| ()), Err(TcgPlusError::NotPlayed));
    assert_eq!(tcg.history(1).await.map(|_| ()), Err(TcgPlusError::NotPlayed));
    assert_eq!(tcg.pairing(1).await, Err(TcgPlusError::NotPlayed));
}

#[tokio::test(flavor = "current_thread")]
async fn another_bad_request_is_a_refusal_with_tcg_plus_message() {
    let (base, _) = serve(HashMap::from([(
        "/api/user/pairing/2",
        reply(400, r#"{"error":{"code":400,"validations":{}}}"#),
    )]))
    .await;
    assert!(matches!(client(&base).pairing(2).await, Err(TcgPlusError::Refused(why)) if why.contains("400")));
}

#[tokio::test(flavor = "current_thread")]
async fn a_firewalls_plain_403_page_blocks_every_later_call() {
    let (base, seen) = serve(HashMap::from([
        ("/api/user/pairing/1", reply(403, FORBIDDEN_PAGE)),
        ("/api/user/pairing/2", ok(r#"{"success":{"match":{}}}"#)),
    ]))
    .await;
    let tcg = client(&base);
    assert_eq!(tcg.pairing(1).await, Err(TcgPlusError::Blocked));
    assert_eq!(
        tcg.pairing(2).await,
        Err(TcgPlusError::Blocked),
        "the next call doesn't go out"
    );
    assert_eq!(
        seen.lock().expect("not poisoned").len(),
        1,
        "one call only reached TCG+"
    );
}

#[tokio::test(flavor = "current_thread")]
async fn a_rate_limit_429_blocks_too() {
    let (base, _) = serve(HashMap::from([(
        "/api/user/pairing/1",
        reply(429, "Too Many Requests"),
    )]))
    .await;
    assert_eq!(client(&base).pairing(1).await, Err(TcgPlusError::Blocked));
}

#[tokio::test(flavor = "current_thread")]
async fn a_403_with_tcg_plus_json_is_a_refusal_not_a_block() {
    let (base, _) = serve(HashMap::from([(
        "/api/user/pairing/1",
        reply(403, r#"{"error":{"code":403,"message":"not allowed"}}"#),
    )]))
    .await;
    let tcg = client(&base);
    assert!(matches!(tcg.pairing(1).await, Err(TcgPlusError::Refused(_))));
    assert!(tcg.pairing(1).await.is_err(), "a refusal doesn't block the later calls");
}

#[tokio::test(flavor = "current_thread")]
async fn a_strange_answer_or_a_non_json_success_is_unexpected() {
    let (base, _) = serve(HashMap::from([
        ("/api/user/pairing/3", ok(r#"{"success":{"match":"not an object"}}"#)),
        ("/api/user/pairing/4", ok("not json")),
    ]))
    .await;
    let tcg = client(&base);
    assert!(matches!(tcg.pairing(3).await, Err(TcgPlusError::Unexpected(_))));
    assert!(matches!(tcg.pairing(4).await, Err(TcgPlusError::Unexpected(_))));
}

#[tokio::test(flavor = "current_thread")]
async fn a_failing_gateway_without_json_is_a_refusal_with_its_status() {
    let (base, _) = serve(HashMap::from([(
        "/api/user/pairing/2",
        reply(502, "<html>bad gateway</html>"),
    )]))
    .await;
    assert!(matches!(client(&base).pairing(2).await, Err(TcgPlusError::Refused(why)) if why.contains("502")));
}

#[tokio::test(flavor = "current_thread")]
async fn an_answer_over_its_cap_is_refused_as_unexpected() {
    let big = format!(r#"{{"success":"{}"}}"#, "x".repeat((4 << 20) + 1));
    let (base, _) = serve(HashMap::from([("/api/user/pairing/1", ok(&big))])).await;
    assert!(matches!(
        client(&base).pairing(1).await,
        Err(TcgPlusError::Unexpected(_))
    ));
}

#[tokio::test(flavor = "current_thread")]
async fn a_redirect_is_not_followed_so_the_token_stays_with_tcg_plus() {
    let (elsewhere, seen_elsewhere) = serve(HashMap::from([("/steal", ok(r#"{"success":{"match":{}}}"#))])).await;
    let (base, _) = serve(HashMap::from([(
        "/api/user/pairing/1",
        reply(302, &format!("{elsewhere}/steal")),
    )]))
    .await;
    assert!(matches!(client(&base).pairing(1).await, Err(TcgPlusError::Refused(why)) if why.contains("302")));
    assert!(
        seen_elsewhere.lock().expect("not poisoned").is_empty(),
        "the token went elsewhere"
    );
}

#[tokio::test(flavor = "current_thread")]
async fn an_unreachable_tcg_plus_is_a_network_error() {
    let free = std::net::TcpListener::bind("127.0.0.1:0")
        .expect("binds")
        .local_addr()
        .expect("address");
    assert!(matches!(
        client(&format!("http://{free}")).pairing(1).await,
        Err(TcgPlusError::Network(_))
    ));
}

#[test]
fn a_base_or_a_proxy_that_would_leak_the_token_is_refused_at_the_start() {
    assert!(matches!(
        TcgPlus::new("http://x", "t", Some("not a proxy url")),
        Err(TcgPlusError::Network(_))
    ));
    let through_tor = TcgPlus::new(timtapper_tcg_plus::API_BASE, "t", Some("socks5h://127.0.0.1:9050"));
    assert!(
        through_tor.is_ok(),
        "a SOCKS proxy is taken (nothing is sent until a call)"
    );
    assert!(
        matches!(
            TcgPlus::new(timtapper_tcg_plus::API_BASE, "t", Some("socks5://127.0.0.1:9050")),
            Err(TcgPlusError::Network(_))
        ),
        "a proxy that leaves name lookups here is refused"
    );
    assert!(matches!(
        TcgPlus::new("ftp://x", "t", None),
        Err(TcgPlusError::Network(_))
    ));
}
