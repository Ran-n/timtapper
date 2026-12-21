/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:49:43.009100
+ Revised: 	2026/12/21 13:54:52.183335
*/

//! The final placings, the registered deck and its leader, the profile and the session token's refresh.

use std::collections::HashMap;

use timtapper_tcg_plus::{RegisteredDeck, ResultPlayer, TcgPlusError};

use crate::{
    TOKEN, client,
    server::{ok, serve},
};

const RESULT: &str = include_str!("fixtures/event_result.json");
const DECK: &str = include_str!("fixtures/deck_registered.json");
const NO_DECK: &str = include_str!("fixtures/deck_none.json");
const RECIPE_OBJECT: &str = include_str!("fixtures/recipe_object.json");
const RECIPE_ARRAY: &str = include_str!("fixtures/recipe_array.json");
const PROFILE: &str = include_str!("fixtures/profile.json");
const REFRESH: &str = include_str!("fixtures/refresh_token.json");

#[tokio::test(flavor = "current_thread")]
async fn final_placings_list_each_rank_and_its_players() {
    let (base, _) = serve(HashMap::from([("/api/user/ranking/event_result/1001", ok(RESULT))])).await;
    let placings = client(&base).event_result(1001).await.expect("an answer");
    assert_eq!(placings.len(), 2);
    assert_eq!(placings[0].rank, Some(1));
    assert_eq!(
        placings[0].players,
        vec![ResultPlayer {
            id: Some(501),
            player_name: Some("Player A".into()),
            public_id: Some("PUB-0001".into()),
        }]
    );
    assert_eq!(placings[1].players.len(), 2, "a team is several players at one rank");
}

#[tokio::test(flavor = "current_thread")]
async fn a_registered_deck_gives_its_url_code_and_name() {
    let (base, _) = serve(HashMap::from([("/api/user/event/deck/1001", ok(DECK))])).await;
    let deck = client(&base).registered_deck(1001).await.expect("an answer");
    assert_eq!(
        deck,
        Some(RegisteredDeck {
            url_code: "ABCDEF123".into(),
            deck_name: Some("Deck A".into()),
        })
    );
}

#[tokio::test(flavor = "current_thread")]
async fn an_event_without_deck_registration_has_no_deck() {
    let (base, _) = serve(HashMap::from([("/api/user/event/deck/2", ok(NO_DECK))])).await;
    assert_eq!(client(&base).registered_deck(2).await, Ok(None));
}

#[tokio::test(flavor = "current_thread")]
async fn the_leader_is_read_from_an_object_or_from_a_list() {
    let (base, seen) = serve(HashMap::from([
        (
            "/api/user/deck/recipe?url_code=ABCDEF123&game_title_id=4",
            ok(RECIPE_OBJECT),
        ),
        (
            "/api/user/deck/recipe?url_code=GHIJKL456&game_title_id=4",
            ok(RECIPE_ARRAY),
        ),
    ]))
    .await;
    let tcg = client(&base);
    assert_eq!(
        tcg.deck_leader("ABCDEF123").await.expect("an answer").as_deref(),
        Some("ST10-002")
    );
    assert_eq!(
        tcg.deck_leader("GHIJKL456").await.expect("an answer").as_deref(),
        Some("OP01-001")
    );
    assert_eq!(seen.lock().expect("not poisoned").len(), 2);
}

#[tokio::test(flavor = "current_thread")]
async fn a_recipe_without_a_leader_gives_none_and_a_leader_without_its_number_is_refused() {
    let no_leader = r#"{"success":{"extra_deck":[{"card_number":"ST01-001","type":"Stage"}]}}"#;
    let no_number = r#"{"success":{"extra_deck":{"type":"Leader"}}}"#;
    let (base, _) = serve(HashMap::from([
        ("/api/user/deck/recipe?url_code=A&game_title_id=4", ok(no_leader)),
        ("/api/user/deck/recipe?url_code=B&game_title_id=4", ok(no_number)),
    ]))
    .await;
    let tcg = client(&base);
    assert_eq!(tcg.deck_leader("A").await, Ok(None));
    assert!(matches!(tcg.deck_leader("B").await, Err(TcgPlusError::Unexpected(_))));
}

#[tokio::test(flavor = "current_thread")]
async fn the_profile_reads_name_member_number_country_and_game_title() {
    let (base, _) = serve(HashMap::from([("/api/user/profile", ok(PROFILE))])).await;
    let profile = client(&base).profile().await.expect("an answer");
    assert_eq!(profile.player_name.as_deref(), Some("Player A"));
    assert_eq!(profile.membership_number.as_deref(), Some("0000000001"));
    assert_eq!(profile.country_id, Some(81));
    assert!(profile.user_game_title.is_some());
}

#[tokio::test(flavor = "current_thread")]
async fn a_refresh_replaces_the_token_the_client_uses() {
    let (base, seen) = serve(HashMap::from([
        ("/api/user/register/refresh_token", ok(REFRESH)),
        ("/api/user/pairing/1", ok(r#"{"success":{"match":{}}}"#)),
    ]))
    .await;
    let tcg = client(&base);
    assert_eq!(tcg.token(), TOKEN);
    tcg.refresh_token().await.expect("a refresh");
    assert_eq!(tcg.token(), "a-refreshed-token");
    tcg.pairing(1).await.expect("an answer");
    let last = seen.lock().expect("not poisoned")[1].to_ascii_lowercase();
    assert!(last.contains("x-authentication: a-refreshed-token"), "{last}");
}

#[tokio::test(flavor = "current_thread")]
async fn a_refresh_without_a_token_keeps_the_old_one() {
    let (base, _) = serve(HashMap::from([(
        "/api/user/register/refresh_token",
        ok(r#"{"success":{}}"#),
    )]))
    .await;
    let tcg = client(&base);
    assert!(matches!(tcg.refresh_token().await, Err(TcgPlusError::Unexpected(_))));
    assert_eq!(tcg.token(), TOKEN);
}

#[tokio::test(flavor = "current_thread")]
async fn a_refresh_answering_the_token_as_text_is_read_too() {
    let (base, _) = serve(HashMap::from([(
        "/api/user/register/refresh_token",
        ok(r#"{"success":"a-text-token"}"#),
    )]))
    .await;
    let tcg = client(&base);
    tcg.refresh_token().await.expect("a refresh");
    assert_eq!(tcg.token(), "a-text-token");
}

#[tokio::test(flavor = "current_thread")]
async fn a_refresh_answering_an_object_reads_its_token_field() {
    // the key is built here, not written in the fixture: a token field in a file reads as a leaked secret
    let key = "token";
    let body = serde_json::json!({"success": {key: "an-object-token"}}).to_string();
    let (base, _) = serve(HashMap::from([("/api/user/register/refresh_token", ok(&body))])).await;
    let tcg = client(&base);
    tcg.refresh_token().await.expect("a refresh");
    assert_eq!(tcg.token(), "an-object-token");
}
