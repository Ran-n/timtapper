/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 12:45:09.839612
+ Revised: 	2026/12/25 00:04:27.162988
*/

//! The owner's Upcoming command (item 55) against the same fake TCG+ as the owner's other tests: the search around the
//! store of an imported event, no search without one, and a refused search. No test touches the network.

use timtapper_prefs::TCG_PLUS_UPCOMING_KM;
use timtapper_tcg_import::ImportReason;
use timtapper_ui_tcg_plus::UpcomingState;

use super::owner::Command;
use super::owner_tests::server::{Reply, Seen, ok, serve, status};
use super::owner_tests::{DETAIL, FIRST, Rig, TOKEN, ask, make_rig, played, route, runtime, sent};

const MASTER: &str = r#"{"success":{"master":{"app_version":[{"value":"2.64.1"}]}}}"#;
/// The first event of the search's fixture.
const LISTED: i64 = 700_001;
const SEARCH: &str = include_str!("../../../../platform/tcg_plus/tests/tcg_plus/fixtures/event_list.json");

const QUESTIONS: &str = include_str!("../../../../platform/tcg_plus/tests/tcg_plus/fixtures/questionnaire.json");

/// An owner whose one imported event was played at a store with a place, and TCG+'s answer to the search.
async fn rig_with_a_store(search: Reply) -> (Rig, Seen) {
    let placed = DETAIL.replacen(
        "\"event\":{",
        "\"event\":{\"event_place_geo\":{\"x\":0.0113,\"y\":0.0581},",
        1,
    );
    assert_ne!(placed, DETAIL, "the fixture's event took a place");
    let mut routes = played(FIRST);
    routes[0].1 = vec![ok(&placed)];
    routes.push(route("/api/user/event/list", search));
    let (base, seen) = serve(routes).await;
    let mut rig = make_rig(base, TOKEN);
    ask(&mut rig.owner, |reply| Command::ImportOne(FIRST, reply))
        .await
        .expect("an import");
    (rig, seen)
}

#[test]
fn upcoming_without_a_played_store_has_nothing_to_search_around_and_makes_no_call() {
    runtime().block_on(async {
        let (base, seen) = serve(Vec::new()).await;
        let mut rig = make_rig(base, TOKEN);
        let view = ask(&mut rig.owner, Command::Upcoming).await.expect("a view");
        assert!(view.centres.is_empty() && view.rows.is_empty(), "{view:?}");
        assert_eq!(view.chosen, None);
        assert!(sent(&seen, "GET").is_empty());
    });
}

#[test]
fn upcoming_searches_around_the_played_store_and_lists_the_soonest_first() {
    runtime().block_on(async {
        let (mut rig, seen) = rig_with_a_store(ok(SEARCH)).await;
        rig.owner
            .settings
            .set(TCG_PLUS_UPCOMING_KM, "50")
            .expect("the radius is kept");
        let view = ask(&mut rig.owner, Command::Upcoming).await.expect("a view");
        assert_eq!(view.centres.len(), 1);
        assert_eq!(view.chosen.as_deref(), Some(view.centres[0].store.as_str()));
        assert_eq!(view.km, 50);
        assert!(!view.rows.is_empty(), "the fixture's events are listed");
        assert!(view.rows.is_sorted_by_key(|row| row.starts.clone()), "{:?}", view.rows);
        assert!(view.rows.iter().all(|row| row.state != UpcomingState::Entered));
        let searches = sent(&seen, "GET /api/user/event/list?");
        assert_eq!(searches.len(), 1, "one page holds every event");
        assert!(
            searches[0].contains("current_lat=0.0113&current_lng=0.0581"),
            "the store's place: {}",
            searches[0]
        );
    });
}

#[test]
fn a_refused_search_is_an_error_not_an_empty_list() {
    runtime().block_on(async {
        let (mut rig, _seen) = rig_with_a_store(status(500, "{}")).await;
        assert!(ask(&mut rig.owner, Command::Upcoming).await.is_err());
    });
}

/// Regression: after an entry whose answer never came, the list the person was told to check still said "Open now".
#[test]
fn the_list_read_after_an_entry_asks_tcg_plus_who_is_entered() {
    runtime().block_on(async {
        let (mut rig, seen, listed) = rig_that_lists_an_entry().await;
        let before = ask(&mut rig.owner, Command::Upcoming).await.expect("a view");
        assert!(before.rows.iter().all(|row| row.state != UpcomingState::Entered));
        assert!(sent(&seen, "GET /api/user/my/event").is_empty(), "nothing was sent yet");

        let outcome = ask(&mut rig.owner, |reply| Command::Enter(listed, Vec::new(), reply)).await;
        assert_eq!(outcome, Err(ImportReason::Other), "an answer that can't be read");
        assert_eq!(sent(&seen, "POST ").len(), 1);
        assert!(
            ask(&mut rig.owner, Command::Upcoming).await.is_err(),
            "the entered events can't be read"
        );
        let after = ask(&mut rig.owner, Command::Upcoming).await.expect("a view");
        let row = after.rows.iter().find(|row| row.tcg_id == listed).expect("the event");
        assert_eq!(row.state, UpcomingState::Entered);
        ask(&mut rig.owner, Command::Upcoming).await.expect("a view");
        assert_eq!(sent(&seen, "GET /api/user/my/event").len(), 2, "read once it is known");
    });
}

/// An owner near a store whose search lists an event; its entry gets no readable answer, and TCG+'s entered events
/// fail once and then hold it. The event's id comes last.
async fn rig_that_lists_an_entry() -> (Rig, Seen, i64) {
    let listed = LISTED;
    let entered = format!(
        r#"{{"success":{{"events":[{{"id":900,"event_id":{listed},"start_datetime":"2026-12-28 09:30:00"}}],"total":"1"}}}}"#
    );
    let placed = DETAIL.replacen(
        "\"event\":{",
        "\"event\":{\"event_place_geo\":{\"x\":0.0113,\"y\":0.0581},",
        1,
    );
    let mut routes = played(FIRST);
    routes[0].1 = vec![ok(&placed)];
    routes.push(route("/api/user/event/list", ok(SEARCH)));
    routes.push(route("/masterdata", ok(MASTER)));
    routes.push(route(
        &format!("/api/user/event/{listed}/before_application_questionnaire"),
        ok(QUESTIONS),
    ));
    routes.push(route(&format!("/api/user/event/apply/{listed}"), ok("{}")));
    routes.push((
        "/api/user/my/event?selected_tab=1".into(),
        vec![status(500, "{}"), ok(&entered)],
    ));
    let (base, seen) = serve(routes).await;
    let mut rig = make_rig(base, TOKEN);
    ask(&mut rig.owner, |reply| Command::ImportOne(FIRST, reply))
        .await
        .expect("an import");
    rig.owner
        .settings
        .set(TCG_PLUS_UPCOMING_KM, "50")
        .expect("the radius is kept");
    (rig, seen, listed)
}
