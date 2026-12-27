/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 15:15:17.624866
+ Revised: 	2026/12/27 06:08:10.385819
*/

//! One event imported or refreshed: the mapped event, its rounds and their results, its standings table, and what TCG+
//! doesn't give (an event not played, rounds not shown, a battle royale).

use timtapper_events::{EventChange, EventStore, EventType, GameResult, Kind, NewEvent, Source};
use timtapper_tcg_importer::ImportError;
use timtapper_tcg_plus::TcgPlusError;

use crate::{
    DETAIL, MemQueue, Route, STANDINGS, STANDINGS_ONE_PLAYER, TOKEN, Vault, battle_royale, blocked_then, event_routes,
    importer, no_deck, not_played, played,
    server::{ok, serve, status},
    store, stored_under, tcg, with_leader_deck,
};

#[tokio::test]
async fn an_event_is_stored_whole_with_its_rounds_standings_and_the_leader() {
    let mut routes = event_routes(1001);
    routes.extend(with_leader_deck(1001));
    let (base, _) = serve(routes).await;
    let vault = Vault::default();
    let store = store();
    let mut importer = importer(tcg(&base), &vault, MemQueue::default()).with_leaders(|c| c == "OP01-001");
    let done = importer.import_one(&store, 1001).await.expect("imported");
    assert!(done.created);
    assert_eq!(done.rounds, 5);
    let stored = store.borrow().event(done.event_id).expect("reads");
    // the series title is only its type ("Regionals"): the store's name is the event's (`short_name`)
    assert_eq!(stored.name, "Store A");
    assert_eq!(stored.event_type.key(), "regional");
    assert_eq!(stored.date, "2026-12-13");
    assert_eq!(stored.leader.as_ref().map(|l| l.code.as_str()), Some("OP01-001"));
    assert_eq!((stored.players, stored.placement), (Some(4), Some(1)));
    assert_eq!(stored.source, Source::TcgPlus);
    let kinds: Vec<Kind> = stored.rounds.iter().map(|r| r.kind).collect();
    assert_eq!(kinds, [Kind::Swiss, Kind::Bye, Kind::Swiss, Kind::Swiss, Kind::Swiss]);
    let results: Vec<Option<GameResult>> = stored.rounds.iter().map(timtapper_events::Round::result).collect();
    assert_eq!(
        results,
        [
            Some(GameResult::Win),
            Some(GameResult::Win),
            Some(GameResult::Loss),
            None,
            Some(GameResult::Loss)
        ],
        "each round's result is TCG+'s (the round 5 both-lose one is a loss, the hidden one has none)"
    );
    let table = store.borrow().standings(done.event_id, 4).expect("reads");
    assert_eq!(table.len(), 4, "the table is saved as round 4");
    assert!(table[0].is_self && table[0].player_name == "Player A");
}

/// Regression: a big organiser's event with no series title, only its own, was stored as `other` under the
/// organiser's name.
#[tokio::test]
async fn an_event_with_only_its_own_title_gets_its_type_and_name_from_it() {
    let mut routes = event_routes(1001);
    routes.push(no_deck(1001));
    let detail = DETAIL.replace(
        r#""event_series_title":"Regionals""#,
        r#""event_title":"Treasure Cup Springfield ""#,
    );
    assert_ne!(detail, DETAIL, "the fixture's series title is replaced");
    routes[0].1 = vec![ok(&detail)];
    let (base, _) = serve(routes).await;
    let vault = Vault::default();
    let store = store();
    let mut importer = importer(tcg(&base), &vault, MemQueue::default());
    let done = importer.import_one(&store, 1001).await.expect("imported");
    let stored = store.borrow().event(done.event_id).expect("reads");
    assert_eq!(
        (stored.name.as_str(), stored.event_type.key()),
        ("Springfield", "treasure_cup")
    );
}

#[tokio::test]
async fn a_second_import_refreshes_the_same_event_and_keeps_one_copy() {
    let (base, _) = serve(played(1001)).await;
    let vault = Vault::default();
    let store = store();
    let mut importer = importer(tcg(&base), &vault, MemQueue::default());
    let first = importer.import_one(&store, 1001).await.expect("imported");
    let second = importer.import_one(&store, 1001).await.expect("refreshed");
    assert!(first.created && !second.created);
    assert_eq!(first.event_id, second.event_id);
    assert_eq!(stored_under(&store, 1001), 1);
}

#[tokio::test]
async fn a_second_table_is_saved_under_its_own_round_and_the_first_stays() {
    let later = STANDINGS.replace("\"round_no\":\"4\"", "\"round_no\":\"5\"");
    let mut routes: Vec<Route> = event_routes(1001)
        .into_iter()
        .filter(|(key, _)| !key.ends_with("/standing"))
        .collect();
    routes.push(("/api/user/event/1001/standing".into(), vec![ok(STANDINGS), ok(&later)]));
    routes.push(no_deck(1001));
    let (base, _) = serve(routes).await;
    let vault = Vault::default();
    let store = store();
    let mut importer = importer(tcg(&base), &vault, MemQueue::default());
    let first = importer.import_one(&store, 1001).await.expect("imported");
    importer.import_one(&store, 1001).await.expect("refreshed");
    assert_eq!(store.borrow().standings(first.event_id, 4).expect("reads").len(), 4);
    assert_eq!(store.borrow().standings(first.event_id, 5).expect("reads").len(), 4);
}

#[tokio::test]
async fn an_event_the_player_did_not_play_is_refused_and_nothing_is_stored() {
    let (base, _) = serve(vec![not_played("/api/user/event/1003".into())]).await;
    let vault = Vault::default();
    let store = store();
    let mut importer = importer(tcg(&base), &vault, MemQueue::default());
    let error = importer.import_one(&store, 1003).await.err();
    assert!(matches!(error, Some(ImportError::Tcg(TcgPlusError::NotPlayed))));
    assert_eq!(stored_under(&store, 1003), 0);
}

#[tokio::test]
async fn an_event_with_no_rounds_or_table_still_imports_what_exists() {
    let mut routes = vec![
        ("/api/user/event/1004".into(), vec![ok(DETAIL)]),
        not_played("/api/user/event/1004/history".into()),
        not_played("/api/user/event/1004/standing".into()),
    ];
    routes.push((
        "/api/user/ranking/event_result/1004".into(),
        vec![ok(r#"{"success":{"rankings":[]}}"#)],
    ));
    routes.push((
        "/api/user/event/deck/1004".into(),
        vec![ok(r#"{"success":{"registered_deck":null}}"#)],
    ));
    let (base, _) = serve(routes).await;
    let vault = Vault::default();
    let store = store();
    let mut importer = importer(tcg(&base), &vault, MemQueue::default());
    let done = importer.import_one(&store, 1004).await.expect("imported");
    let stored = store.borrow().event(done.event_id).expect("reads");
    assert!(stored.rounds.is_empty());
    assert_eq!(stored.players, Some(57), "the applicants, as there is no table");
    assert!(!stored.dropped && stored.placement.is_none());
}

#[tokio::test]
async fn a_battle_royale_is_refused_as_not_read_yet() {
    let mut routes = event_routes(1005);
    routes.retain(|(key, _)| !key.ends_with("/history"));
    routes.push(battle_royale(1005));
    let (base, _) = serve(routes).await;
    let vault = Vault::default();
    let store = store();
    let mut importer = importer(tcg(&base), &vault, MemQueue::default());
    let error = importer.import_one(&store, 1005).await.err();
    assert!(matches!(error, Some(ImportError::Tcg(TcgPlusError::Unsupported(_)))));
}

#[tokio::test]
async fn a_refresh_by_stored_id_needs_a_tcg_plus_event_and_a_manual_one_is_refused() {
    let (base, _) = serve(played(1001)).await;
    let vault = Vault::default();
    let store = store();
    let manual = store
        .borrow_mut()
        .create_event(&NewEvent {
            name: "By hand".into(),
            event_type: EventType::from_key("locals").expect("a type"),
            date: "2026-12-20".into(),
            leader: None,
        })
        .expect("created");
    let mut importer = importer(tcg(&base), &vault, MemQueue::default());
    assert!(
        importer.refresh(&store, manual.id).await.is_err(),
        "a manual event has no TCG+ event"
    );
    let linked = importer.import_one(&store, 1001).await.expect("imported");
    let again = importer.refresh(&store, linked.event_id).await.expect("refreshed");
    assert!(!again.created);
}

/// Regression: a refresh reads for some seconds, and one that ended after the person deleted its event stored it again.
#[tokio::test]
async fn an_event_deleted_while_it_is_refreshed_stays_deleted() {
    let (base, seen) = serve(played(1001)).await;
    let vault = Vault::default();
    let store = store();
    let mut importer = importer(tcg(&base), &vault, MemQueue::default());
    let event = importer.import_one(&store, 1001).await.expect("imported").event_id;
    let before = seen.lock().expect("not poisoned").len();
    let delete = async {
        while seen.lock().expect("not poisoned").len() == before {
            tokio::task::yield_now().await;
        }
        store.borrow_mut().delete_event(event).expect("deleted");
    };
    let (refreshed, ()) = tokio::join!(importer.refresh(&store, event), delete);
    assert!(refreshed.is_err());
    assert!(store.borrow().events().expect("reads").is_empty());
}

#[tokio::test]
async fn a_block_on_a_call_is_refused_as_blocked() {
    let (base, _) = serve(vec![blocked_then("/api/user/event/1006")]).await;
    let vault = Vault::default();
    let store = store();
    let mut importer = importer(tcg(&base), &vault, MemQueue::default());
    let error = importer.import_one(&store, 1006).await.err();
    assert!(matches!(error, Some(ImportError::Tcg(TcgPlusError::Blocked))));
}

/// A best-of-three event's rounds, one per case: 2-1, both-lose 1-1 (draw counted), an automatic loss, a bye, two
/// draws and a loss, a single win, and a hidden result.
const BEST_OF_THREE_ROUNDS: &str = r#"{"success":{"user":{"player_name":"Player A","membership_number":"0000000001"},
"event":{"is_battle_royale":false},"rounds":[
{"round_no":1,"table_no":1,"opponent_users":[{"player_name":"Player B","membership_number":"0000000002"}],"is_win":true,
 "is_by_win":false,"win_count":2,"lose_count":1,"draw_count":0,"match_point":3,"is_both_lose":false,"is_user_data_hidden":false},
{"round_no":2,"table_no":2,"opponent_users":[{"player_name":"Player C","membership_number":"0000000003"}],"is_win":false,
 "is_by_win":false,"win_count":1,"lose_count":1,"draw_count":1,"match_point":0,"is_both_lose":true,"is_user_data_hidden":false},
{"round_no":3,"table_no":3,"opponent_users":[{"player_name":"LOSS@@@","membership_number":null}],"is_win":false,
 "is_by_win":false,"win_count":0,"lose_count":0,"draw_count":0,"match_point":0,"is_both_lose":false,"is_user_data_hidden":false},
{"round_no":4,"table_no":4,"opponent_users":[{"player_name":"BYE@@@","membership_number":null}],"is_win":true,
 "is_by_win":true,"win_count":0,"lose_count":0,"draw_count":0,"match_point":3,"is_both_lose":false,"is_user_data_hidden":false},
{"round_no":5,"table_no":5,"opponent_users":[{"player_name":"Player D","membership_number":"0000000004"}],"is_win":false,
 "is_by_win":false,"win_count":0,"lose_count":1,"draw_count":2,"match_point":0,"is_both_lose":false,"is_user_data_hidden":false},
{"round_no":6,"table_no":6,"opponent_users":[{"player_name":"Player E","membership_number":"0000000005"}],"is_win":true,
 "is_by_win":false,"win_count":1,"lose_count":0,"draw_count":0,"match_point":3,"is_both_lose":false,"is_user_data_hidden":false},
{"round_no":7,"table_no":7,"opponent_users":[{"player_name":null,"membership_number":null}],"is_win":null,
 "is_by_win":false,"win_count":0,"lose_count":0,"draw_count":0,"match_point":null,"is_both_lose":false,"is_user_data_hidden":true}
]}}"#;

#[tokio::test]
async fn every_round_of_a_best_of_three_event_has_the_result_tcg_plus_gave() {
    let mut routes = event_routes(1007);
    routes.retain(|(key, _)| !key.ends_with("/history") && !key.ends_with("/standing"));
    routes.push(("/api/user/event/1007/history".into(), vec![ok(BEST_OF_THREE_ROUNDS)]));
    routes.push((
        "/api/user/event/1007/standing".into(),
        vec![ok(
            &STANDINGS.replace("\"is_best_of_one\":true", "\"is_best_of_one\":false")
        )],
    ));
    routes.push(no_deck(1007));
    let (base, _) = serve(routes).await;
    let vault = Vault::default();
    let store = store();
    let mut importer = importer(tcg(&base), &vault, MemQueue::default());
    let done = importer.import_one(&store, 1007).await.expect("imported");
    let stored = store.borrow().event(done.event_id).expect("reads");
    let results: Vec<Option<GameResult>> = stored.rounds.iter().map(timtapper_events::Round::result).collect();
    assert_eq!(
        results,
        [
            Some(GameResult::Win),
            Some(GameResult::Loss),
            Some(GameResult::Loss),
            Some(GameResult::Win),
            Some(GameResult::Loss),
            Some(GameResult::Win),
            None,
        ]
    );
    assert_eq!(stored.rounds[0].best_of, 3);
    assert_eq!(stored.rounds[3].kind, Kind::Bye);
    assert_eq!(done.contradicted_rounds, 0, "every count agrees with its result");
}

#[tokio::test]
async fn a_refused_results_or_deck_leaves_that_part_out_and_the_rounds_still_import() {
    let mut routes: Vec<Route> = event_routes(1008)
        .into_iter()
        .filter(|(key, _)| !key.contains("event_result"))
        .collect();
    routes.push((
        "/api/user/ranking/event_result/1008".into(),
        vec![status(400, r#"{"error":{"code":400}}"#)],
    ));
    routes.push(("/api/user/event/deck/1008".into(), vec![status(500, "{}")]));
    let (base, _) = serve(routes).await;
    let vault = Vault::default();
    let store = store();
    let mut importer = importer(tcg(&base), &vault, MemQueue::default());
    let done = importer
        .import_one(&store, 1008)
        .await
        .expect("imported without the results or the deck");
    let stored = store.borrow().event(done.event_id).expect("reads");
    assert_eq!(stored.rounds.len(), 5, "the rounds still import");
    assert_eq!(stored.placement, None, "no results: the placing is not known yet");
    assert!(stored.leader.is_none());
    assert_eq!(
        store.borrow().standings(done.event_id, 4).expect("reads").len(),
        4,
        "the table still saves"
    );
}

#[tokio::test]
async fn an_import_into_the_app_store_works_like_a_test_store() {
    let (base, _) = serve(played(1001)).await;
    let vault = Vault::default();
    let store =
        timtapper_storage::SharedStore::new(timtapper_storage::SqliteStore::create_in_memory().expect("a store"));
    let mut importer = importer(tcg(&base), &vault, MemQueue::default());
    let done = importer.import_one(&store, 1001).await.expect("imported");
    assert!(done.created);
    assert_eq!(store.event(done.event_id).expect("reads").tcg_plus_event_id, Some(1001));
}

#[tokio::test]
async fn a_one_player_row_with_a_blank_name_stores_the_players_name_and_a_hidden_row_stores_none() {
    let mut routes: Vec<Route> = played(1001)
        .into_iter()
        .filter(|(key, _)| !key.ends_with("/standing"))
        .collect();
    routes.push(("/api/user/event/1001/standing".into(), vec![ok(STANDINGS_ONE_PLAYER)]));
    let (base, _) = serve(routes).await;
    let vault = Vault::default();
    *vault.0.borrow_mut() = Some(TOKEN.into());
    let store = store();
    let mut importer = importer(tcg(&base), &vault, MemQueue::default());
    let done = importer.import_one(&store, 1001).await.expect("imported");
    let table = store.borrow().standings(done.event_id, 4).expect("reads");
    let names: Vec<&str> = table.iter().map(|row| row.player_name.as_str()).collect();
    assert_eq!(names, ["Player A", "Player B", ""], "the hidden row has no name");
    assert!(table[0].is_self);
}

#[tokio::test]
async fn an_import_takes_the_set_of_its_day_and_a_refresh_keeps_a_set_the_person_removed() {
    let (base, _) = serve(played(1001)).await;
    let vault = Vault::default();
    *vault.0.borrow_mut() = Some(TOKEN.into());
    let store = store();
    let mut importer = importer(tcg(&base), &vault, MemQueue::default()).with_sets(|_| Some("OP01".into()));
    let first = importer.import_one(&store, 1001).await.expect("imported");
    assert_eq!(
        store.borrow().event(first.event_id).expect("reads").set_code.as_deref(),
        Some("OP01")
    );
    // the person takes the set off: the refresh leaves that mark alone
    let removed = EventChange {
        set_code: Some(None),
        ..EventChange::default()
    };
    store
        .borrow_mut()
        .update_event(first.event_id, &removed)
        .expect("edited");
    importer.refresh(&store, first.event_id).await.expect("refreshed");
    assert_eq!(store.borrow().event(first.event_id).expect("reads").set_code, None);
}

#[tokio::test]
async fn a_name_the_person_typed_survives_a_refresh() {
    let (base, _) = serve(played(1001)).await;
    let vault = Vault::default();
    *vault.0.borrow_mut() = Some(TOKEN.into());
    let store = store();
    let mut importer = importer(tcg(&base), &vault, MemQueue::default());
    let first = importer.import_one(&store, 1001).await.expect("imported");
    let renamed = EventChange {
        name: Some("My own name".into()),
        ..EventChange::default()
    };
    store
        .borrow_mut()
        .update_event(first.event_id, &renamed)
        .expect("renamed");
    importer.refresh(&store, first.event_id).await.expect("refreshed");
    assert_eq!(store.borrow().event(first.event_id).expect("reads").name, "My own name");
}
