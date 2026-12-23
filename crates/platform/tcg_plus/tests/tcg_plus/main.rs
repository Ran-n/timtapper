/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/13 21:25:56.096273
+ Revised: 	2026/12/23 04:24:34.766029
*/

//! The TCG+ client against a local server answering as TCG+'s API does (shapes from its website's script,
//! fixtures anonymised by hand: no real names, member numbers or tokens): the headers every call sends, each answer
//! read, each way a call fails, and the pacer. No test touches the network.

mod entry;
mod errors;
mod event_search;
mod events;
mod history;
mod pacer;
mod results;
mod server;
mod withdraw;

use std::{collections::HashMap, time::Duration};

use server::{ok, serve};
use timtapper_tcg_plus::{Opponent, Pairing, Player, TcgPlus};

const TOKEN: &str = "a-session-token";

/// A client for a local server, with no pause between calls (the pacer has its own tests).
fn client(base: &str) -> TcgPlus {
    TcgPlus::new(base, TOKEN, None)
        .expect("a client")
        .with_pause(Duration::ZERO)
}

#[tokio::test(flavor = "current_thread")]
async fn every_call_carries_the_token_and_the_api_version() {
    let (base, seen) = serve(HashMap::from([(
        "/api/user/pairing/7",
        ok(r#"{"success":{"match":{}}}"#),
    )]))
    .await;
    client(&base).pairing(7).await.expect("an answer");
    let request = seen.lock().expect("not poisoned")[0].to_ascii_lowercase();
    assert!(request.contains("x-authentication: a-session-token"), "{request}");
    assert!(request.contains("x-accept-version: v1"), "{request}");
}

/// Regression: TCG+'s firewall answers 403 to a call with no User-Agent or one that doesn't start like a browser's
/// (seen live on 2026-12-21: every call of the first live import was blocked).
#[tokio::test(flavor = "current_thread")]
async fn every_call_says_who_it_is_the_way_tcg_plus_lets_through() {
    let (base, seen) = serve(HashMap::from([(
        "/api/user/pairing/7",
        ok(r#"{"success":{"match":{}}}"#),
    )]))
    .await;
    client(&base).pairing(7).await.expect("an answer");
    let request = seen.lock().expect("not poisoned")[0].to_ascii_lowercase();
    assert!(request.contains("user-agent: mozilla/5.0 (timtapper/"), "{request}");
    assert!(timtapper_tcg_plus::USER_AGENT.starts_with("Mozilla/5.0 ("));
}

#[tokio::test(flavor = "current_thread")]
async fn a_pairing_names_the_round_table_and_opponent() {
    let body = r#"{"success":{"match":{"id":51,"round_no":3,"table_no":12,"has_result":false},
        "opponent_name":"Player B","your_win_count":null,"opponent_win_count":null}}"#;
    let (base, _) = serve(HashMap::from([("/api/user/pairing/7", ok(body))])).await;
    let pairing = client(&base).pairing(7).await.expect("an answer");
    assert_eq!(
        pairing,
        Pairing {
            round_no: Some(3),
            table: Some("12".into()),
            opponent: Opponent::Player(Player {
                name: Some("Player B".into()),
                member: None,
            }),
            has_result: false,
            games: None
        }
    );
}

#[test]
fn the_default_pause_is_two_seconds() {
    assert_eq!(timtapper_tcg_plus::DEFAULT_PAUSE, Duration::from_secs(2));
}

#[test]
fn debug_output_leaves_the_token_out() {
    let shown = format!("{:?}", client("http://x"));
    assert!(!shown.contains(TOKEN), "{shown}");
}
