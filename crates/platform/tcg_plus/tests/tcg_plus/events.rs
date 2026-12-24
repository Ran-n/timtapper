/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:49:42.725238
+ Revised: 	2026/12/24 11:55:33.141865
*/

//! The player's events and one event's details: the tabs and paging, the summaries, the details' fields and the
//! missing ones.

use std::collections::HashMap;

use timtapper_tcg_plus::{EventSummary, EventTab, Page};

use crate::{
    client,
    server::{ok, serve},
};

const MY_EVENTS: &str = include_str!("fixtures/my_event_history.json");
const MY_EVENTS_EMPTY: &str = include_str!("fixtures/my_event_empty.json");
const MY_EVENTS_ENTERED: &str = include_str!("fixtures/my_event_entered.json");
const EVENT_DETAIL: &str = include_str!("fixtures/event_detail.json");

#[tokio::test(flavor = "current_thread")]
async fn the_history_tab_asks_for_past_events_with_the_flag() {
    let path = "/api/user/my/event?selected_tab=3&game_title_id=4&past_event_display_flg=1&limit=20&offset=0";
    let (base, seen) = serve(HashMap::from([(path, ok(MY_EVENTS))])).await;
    let page = client(&base)
        .my_events(EventTab::History, Page { limit: 20, offset: 0 })
        .await
        .expect("an answer");
    assert_eq!(page.total, Some(2));
    assert_eq!(
        page.events[0],
        EventSummary {
            id: 1001,
            start_datetime: Some("2026-12-20 10:00:00".into()),
            timezone: Some("Asia/Tokyo".into()),
            event_series_title: Some("Store Tournament".into()),
            organizer_name: Some("Store A".into()),
            team_count: None,
            team_status_id: None,
            event_id: None,
        }
    );
    let request = seen.lock().expect("not poisoned")[0].clone();
    assert!(request.starts_with(&format!("GET {path} ")), "{request}");
}

#[tokio::test(flavor = "current_thread")]
async fn the_entered_tab_sends_no_past_flag_and_reads_text_counts() {
    let path = "/api/user/my/event?selected_tab=1&game_title_id=4&limit=10&offset=40";
    let (base, seen) = serve(HashMap::from([(path, ok(MY_EVENTS_ENTERED))])).await;
    let page = client(&base)
        .my_events(EventTab::Entered, Page { limit: 10, offset: 40 })
        .await
        .expect("an answer");
    assert_eq!(page.total, Some(1));
    assert_eq!(page.events[0].team_count, Some(4));
    assert_eq!(page.events[0].team_status_id, Some(2));
    let request = seen.lock().expect("not poisoned")[0].clone();
    assert!(!request.contains("past_event_display_flg"), "{request}");
}

#[tokio::test(flavor = "current_thread")]
async fn an_empty_list_is_no_events_and_a_total_of_zero() {
    let path = "/api/user/my/event?selected_tab=3&game_title_id=4&past_event_display_flg=1&limit=20&offset=0";
    let (base, _) = serve(HashMap::from([(path, ok(MY_EVENTS_EMPTY))])).await;
    let page = client(&base)
        .my_events(EventTab::History, Page { limit: 20, offset: 0 })
        .await
        .expect("an answer");
    assert_eq!(page.total, Some(0));
    assert!(page.events.is_empty());
}

#[tokio::test(flavor = "current_thread")]
async fn a_list_without_a_total_or_with_null_events_is_read_as_missing() {
    let path = "/api/user/my/event?selected_tab=3&game_title_id=4&past_event_display_flg=1&limit=20&offset=0";
    let (base, _) = serve(HashMap::from([(path, ok(r#"{"success":{"events":null}}"#))])).await;
    let page = client(&base)
        .my_events(EventTab::History, Page { limit: 20, offset: 0 })
        .await
        .expect("an answer");
    assert_eq!(page.total, None, "TCG+ didn't say how many there are");
    assert!(page.events.is_empty());
}

#[tokio::test(flavor = "current_thread")]
async fn an_event_without_an_id_fails_the_page_rather_than_inventing_one() {
    let path = "/api/user/my/event?selected_tab=1&game_title_id=4&limit=20&offset=0";
    let (base, _) = serve(HashMap::from([(
        path,
        ok(r#"{"success":{"events":[{"title":"?"}],"total":1}}"#),
    )]))
    .await;
    let result = client(&base)
        .my_events(EventTab::Entered, Page { limit: 20, offset: 0 })
        .await;
    assert!(matches!(result, Err(timtapper_tcg_plus::TcgPlusError::Unexpected(_))));
}

#[tokio::test(flavor = "current_thread")]
async fn an_event_details_fields_are_read() {
    let (base, _) = serve(HashMap::from([("/api/user/event/1001", ok(EVENT_DETAIL))])).await;
    let detail = client(&base).event(1001).await.expect("an answer");
    assert_eq!(detail.event_series_title.as_deref(), Some("Regionals"));
    assert_eq!(detail.event_series_type.as_deref(), Some("regional"));
    assert_eq!(detail.event_format.as_deref(), Some("Swiss"));
    assert_eq!(detail.game_format_ids, vec![1, 4]);
    assert_eq!(detail.entry_type.as_deref(), Some("deck_registration"));
    assert_eq!(detail.max_join_count, Some(128));
    assert_eq!(detail.entry_fee.as_deref(), Some("3000"));
    assert_eq!(detail.entry_fee_currency.as_deref(), Some("JPY"));
    assert_eq!(detail.organizer_name.as_deref(), Some("Store A"));
    assert_eq!(detail.start_datetime.as_deref(), Some("2026-12-13 10:00:00"));
    assert_eq!(detail.timezone.as_deref(), Some("Asia/Tokyo"));
    assert_eq!(detail.count_applicants, Some(57));
    assert!(!detail.no_use_tcg_plus);
}

#[tokio::test(flavor = "current_thread")]
async fn an_event_with_nothing_but_no_event_part_is_unexpected() {
    let (base, _) = serve(HashMap::from([("/api/user/event/2", ok(r#"{"success":{}}"#))])).await;
    assert!(matches!(
        client(&base).event(2).await,
        Err(timtapper_tcg_plus::TcgPlusError::Unexpected(_))
    ));
}

#[tokio::test(flavor = "current_thread")]
async fn a_local_only_event_flag_and_null_details_read_as_missing() {
    let body = r#"{"success":{"event":{"event_series_title":"Store Tournament","entry_fee":null,
        "game_format_ids":null,"no_use_tcg_plus":true}}}"#;
    let (base, _) = serve(HashMap::from([("/api/user/event/3", ok(body))])).await;
    let detail = client(&base).event(3).await.expect("an answer");
    assert!(detail.no_use_tcg_plus);
    assert_eq!(detail.entry_fee, None);
    assert!(detail.game_format_ids.is_empty());
    assert_eq!(detail.count_applicants, None);
}

/// Regression: TCG+ writes a euro fee with decimals ("10.000"); read as a whole number it made the whole event
/// unreadable.
#[tokio::test(flavor = "current_thread")]
async fn a_fee_with_decimals_reads_as_written() {
    let body = r#"{"success":{"event":{"event_series_title":"Store Treasure Cup","entry_fee":"10.000",
        "entry_fee_currency_code":"EUR"},"count_applicants":23}}"#;
    let (base, _) = serve(HashMap::from([("/api/user/event/4", ok(body))])).await;
    let detail = client(&base).event(4).await.expect("an answer");
    assert_eq!(detail.entry_fee.as_deref(), Some("10.000"));
    assert_eq!(detail.count_applicants, Some(23));
}

/// Regression: a big organiser's event came with no series title, only its own (`title` in the list), so it was listed
/// and imported under the organiser's name. The series title still wins when both are given.
#[tokio::test(flavor = "current_thread")]
async fn a_listed_event_without_a_series_title_goes_by_its_own() {
    let path = "/api/user/my/event?selected_tab=3&game_title_id=4&past_event_display_flg=1&limit=20&offset=0";
    let body = r#"{"success":{"total":3,"events":[
        {"id":1,"title":"Treasure Cup Springfield ","organizer_name":"Hall A"},
        {"id":2,"title":"One Piece Springfield","event_series_title":"Regionals","organizer_name":"Hall A"},
        {"id":3,"title":" ","event_series_title":null,"organizer_name":"Hall A"}]}}"#;
    let (base, _) = serve(HashMap::from([(path, ok(body))])).await;
    let page = client(&base)
        .my_events(EventTab::History, Page { limit: 20, offset: 0 })
        .await
        .expect("an answer");
    let titles: Vec<_> = page.events.iter().map(|e| e.event_series_title.as_deref()).collect();
    assert_eq!(titles, [Some("Treasure Cup Springfield"), Some("Regionals"), None]);
}

/// Regression: the details call the same title `event_title`.
#[tokio::test(flavor = "current_thread")]
async fn an_events_details_without_a_series_title_give_its_own() {
    let own = r#"{"success":{"event":{"event_title":"Treasure Cup Springfield ","max_join_count":768},"count_applicants":759}}"#;
    let both = r#"{"success":{"event":{"event_title":"One Piece Springfield","event_series_title":"Regionals"}}}"#;
    let (base, _) = serve(HashMap::from([
        ("/api/user/event/5", ok(own)),
        ("/api/user/event/6", ok(both)),
    ]))
    .await;
    let tcg = client(&base);
    let detail = tcg.event(5).await.expect("an answer");
    assert_eq!(detail.event_series_title.as_deref(), Some("Treasure Cup Springfield"));
    assert_eq!((detail.max_join_count, detail.count_applicants), (Some(768), Some(759)));
    let named = tcg.event(6).await.expect("an answer");
    assert_eq!(named.event_series_title.as_deref(), Some("Regionals"));
}
