/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/13 21:25:56.096273
+ Revised: 	2026/12/15 11:36:57.569429
*/

//! The read-only TCG+ client against a local server answering as TCG+'s API does (shapes from its website's script):
//! the headers every call sends, each answer read, and each way a call fails. No test touches the network.

mod server;

use std::collections::HashMap;

use server::{Reply, ok, serve};
use timtapper_tcg_plus::{EventSummary, HistoryRound, Opponent, Pairing, Standing, TcgPlus, TcgPlusError};

const TOKEN: &str = "a-session-token";

fn client(base: &str) -> TcgPlus {
    TcgPlus::new(base, TOKEN, None).expect("a client")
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

#[tokio::test(flavor = "current_thread")]
async fn a_pairing_names_the_round_table_and_opponent() {
    let body = r#"{"success":{"match":{"id":51,"round_no":3,"table_no":12,"has_result":false},
        "opponent_name":"Nami","your_win_count":null,"opponent_win_count":null}}"#;
    let (base, _) = serve(HashMap::from([("/api/user/pairing/7", ok(body))])).await;
    let pairing = client(&base).pairing(7).await.expect("an answer");
    assert_eq!(
        pairing,
        Pairing {
            round_no: Some(3),
            table: Some("12".into()),
            opponent: Opponent::Player("Nami".into()),
            has_result: false,
            games: None
        }
    );
}

#[test]
fn byes_and_losses_are_told_apart_from_names() {
    assert_eq!(Opponent::from_name(Some("BYE@@@")), Opponent::Bye);
    assert_eq!(Opponent::from_name(Some("BYE@@@@")), Opponent::Bye);
    assert_eq!(Opponent::from_name(Some("LOSS@@@Zoro")), Opponent::Loss);
    assert_eq!(Opponent::from_name(Some("  ")), Opponent::Unknown);
    assert_eq!(Opponent::from_name(None), Opponent::Unknown);
    assert_eq!(Opponent::from_name(Some("Usopp")), Opponent::Player("Usopp".into()));
}

#[tokio::test(flavor = "current_thread")]
async fn the_history_reads_each_round_a_bye_as_a_win() {
    let body = r#"{"success":{"user":{},"event":{},"rounds":[
        {"round_no":1,"table_no":"4","opponent_users":[{"player_name":"Nami","membership_number":"123"}],
         "is_win":true,"is_by_win":false,"win_count":1,"lose_count":0,"draw_count":0},
        {"round_no":2,"opponent_users":[],"is_by_win":true},
        {"round_no":3,"opponent_users":[{"player_name":"Zoro"}],"is_win":null}]}}"#;
    let (base, _) = serve(HashMap::from([("/api/user/event/7/history", ok(body))])).await;
    let rounds = client(&base).history(7).await.expect("an answer");
    assert_eq!(rounds.len(), 3);
    assert_eq!(
        rounds[0],
        HistoryRound {
            round_no: Some(1),
            table: Some("4".into()),
            opponent: Opponent::Player("Nami".into()),
            won: Some(true),
            games: (1, 0, 0)
        }
    );
    assert_eq!((rounds[1].opponent.clone(), rounds[1].won), (Opponent::Bye, Some(true)));
    assert_eq!(rounds[2].won, None, "a round without a result yet");
}

#[tokio::test(flavor = "current_thread")]
async fn the_standings_and_the_players_events_are_read() {
    let standing = r#"{"success":{"event":{"rankings":[{"rank":1,"player_name":"Luffy"},{"rank":2}]}}}"#;
    let events = r#"{"success":{"events":[{"id":7,"title":"Store Championship","start_datetime":"2026-12-20 10:00",
        "organizer_name":"A store"}],"total":"1"}}"#;
    let (base, _) = serve(HashMap::from([
        ("/api/user/event/7/standing", ok(standing)),
        ("/api/user/my/event?selected_tab=1", ok(events)),
    ]))
    .await;
    let tcg = client(&base);
    assert_eq!(
        tcg.standings(7).await.expect("an answer"),
        [
            Standing {
                rank: Some(1),
                player: Some("Luffy".into())
            },
            Standing {
                rank: Some(2),
                player: None
            }
        ]
    );
    assert_eq!(
        tcg.my_events(1).await.expect("an answer"),
        [EventSummary {
            id: 7,
            title: Some("Store Championship".into()),
            start_datetime: Some("2026-12-20 10:00".into()),
            organizer_name: Some("A store".into())
        }]
    );
}

#[tokio::test(flavor = "current_thread")]
async fn an_expired_sign_in_a_refusal_and_a_strange_answer_are_told_apart() {
    let (base, _) = serve(HashMap::from([
        (
            "/api/user/pairing/1",
            Reply {
                status: 401,
                body: r#"{"error":{"code":401}}"#.into(),
            },
        ),
        (
            "/api/user/pairing/2",
            Reply {
                status: 400,
                body: r#"{"error":{"code":400,"validations":{}}}"#.into(),
            },
        ),
        ("/api/user/pairing/3", ok(r#"{"success":{"match":"not an object"}}"#)),
        ("/api/user/pairing/4", ok("not json")),
    ]))
    .await;
    let tcg = client(&base);
    assert_eq!(tcg.pairing(1).await, Err(TcgPlusError::SignedOut));
    assert!(matches!(tcg.pairing(2).await, Err(TcgPlusError::Refused(why)) if why.contains("400")));
    assert!(matches!(tcg.pairing(3).await, Err(TcgPlusError::Unexpected(_))));
    assert!(matches!(tcg.pairing(4).await, Err(TcgPlusError::Unexpected(_))));
}

#[tokio::test(flavor = "current_thread")]
async fn an_unreachable_tcg_plus_or_a_bad_proxy_is_a_network_error() {
    // a port nothing listens on: bound, then let go
    let free = std::net::TcpListener::bind("127.0.0.1:0")
        .expect("binds")
        .local_addr()
        .expect("address");
    let tcg = client(&format!("http://{free}"));
    assert!(matches!(tcg.pairing(1).await, Err(TcgPlusError::Network(_))));
    assert!(matches!(
        TcgPlus::new("http://x", TOKEN, Some("not a proxy url")),
        Err(TcgPlusError::Network(_))
    ));
    let through_tor = TcgPlus::new(timtapper_tcg_plus::API_BASE, TOKEN, Some("socks5h://127.0.0.1:9050"));
    assert!(
        through_tor.is_ok(),
        "a SOCKS proxy is taken (nothing is sent until a call)"
    );
    assert!(
        matches!(
            TcgPlus::new(timtapper_tcg_plus::API_BASE, TOKEN, Some("socks5://127.0.0.1:9050")),
            Err(TcgPlusError::Network(_))
        ),
        "a proxy that leaves name lookups here is refused"
    );
}

#[tokio::test(flavor = "current_thread")]
async fn an_answer_over_its_cap_is_refused_as_unexpected() {
    let big = format!(r#"{{"success":"{}"}}"#, "x".repeat((4 << 20) + 1));
    let (base, _) = serve(HashMap::from([("/api/user/pairing/1", ok(&big))])).await;
    let tcg = client(&base);
    assert!(matches!(tcg.pairing(1).await, Err(TcgPlusError::Unexpected(_))));
}
#[tokio::test(flavor = "current_thread")]
async fn an_expired_sign_in_or_a_failing_gateway_without_json_is_still_told_apart() {
    let (base, _) = serve(HashMap::from([
        (
            "/api/user/pairing/1",
            Reply {
                status: 401,
                body: "<html>sign in</html>".into(),
            },
        ),
        (
            "/api/user/pairing/2",
            Reply {
                status: 502,
                body: "<html>bad gateway</html>".into(),
            },
        ),
    ]))
    .await;
    let tcg = client(&base);
    assert_eq!(tcg.pairing(1).await, Err(TcgPlusError::SignedOut));
    assert!(matches!(tcg.pairing(2).await, Err(TcgPlusError::Refused(why)) if why.contains("502")));
}

#[tokio::test(flavor = "current_thread")]
async fn a_redirect_is_not_followed_so_the_token_stays_with_tcg_plus() {
    let (elsewhere, seen_elsewhere) = serve(HashMap::from([("/steal", ok(r#"{"success":{"match":{}}}"#))])).await;
    let (base, _) = serve(HashMap::from([(
        "/api/user/pairing/1",
        Reply {
            status: 302,
            body: format!("{elsewhere}/steal"),
        },
    )]))
    .await;
    assert!(matches!(client(&base).pairing(1).await, Err(TcgPlusError::Refused(why)) if why.contains("302")));
    assert!(
        seen_elsewhere.lock().expect("not poisoned").is_empty(),
        "the token went elsewhere"
    );
}

#[tokio::test(flavor = "current_thread")]
async fn fields_sent_as_null_read_as_missing() {
    let pairing = r#"{"success":{"match":null,"opponent_name":null}}"#;
    let history = r#"{"success":{"rounds":[{"round_no":1,"opponent_users":null,"is_by_win":null,"win_count":null,
        "lose_count":null,"draw_count":null}]}}"#;
    let standing = r#"{"success":{"event":{"rankings":null}}}"#;
    let (base, _) = serve(HashMap::from([
        ("/api/user/pairing/1", ok(pairing)),
        ("/api/user/event/1/history", ok(history)),
        ("/api/user/event/1/standing", ok(standing)),
        (
            "/api/user/my/event?selected_tab=1",
            ok(r#"{"success":{"events":null}}"#),
        ),
    ]))
    .await;
    let tcg = client(&base);
    let read = tcg.pairing(1).await.expect("an answer");
    assert_eq!(read.opponent, Opponent::Unknown);
    assert!(!read.has_result);
    let rounds = tcg.history(1).await.expect("an answer");
    assert_eq!(rounds[0].games, (0, 0, 0));
    assert_eq!(rounds[0].opponent, Opponent::Unknown);
    assert!(tcg.standings(1).await.expect("an answer").is_empty());
    assert!(tcg.my_events(1).await.expect("an answer").is_empty());
    // a standings answer without its event at all is no standings, not a refusal
    let (no_event, _) = serve(HashMap::from([("/api/user/event/2/standing", ok(r#"{"success":{}}"#))])).await;
    assert_eq!(client(&no_event).standings(2).await.expect("an answer"), Vec::new());
}

#[test]
fn debug_output_leaves_the_token_out() {
    let shown = format!("{:?}", client("http://x"));
    assert!(!shown.contains(TOKEN), "{shown}");
}
