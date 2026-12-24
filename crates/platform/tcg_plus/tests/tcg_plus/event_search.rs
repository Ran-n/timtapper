/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 05:30:00.000000
+ Revised: 	2026/12/24 11:56:50.148725
*/

//! The public event search (item 55): the query the website sends, the listed events read from an anonymised answer
//! (fees and currencies, lotteries, hidden capacity, places, an online event left out), a bad item counted and never
//! named, a refusal read as an error, and the query never logged.

use std::{
    collections::HashMap,
    io,
    sync::{Arc, Mutex, OnceLock},
};

use timtapper_tcg_plus::{EventSearch, Page};

use crate::{
    client,
    server::{Reply, ok, serve},
};

const SEARCH: &str = include_str!("fixtures/event_list.json");
const QUERY: &str = "/api/user/event/list?game_title_id=4&current_lat=0.0113&current_lng=0.0581\
    &start_date=2026-12-23&end_date=2027-01-20&limit=50&order=1&distance=25&offset=0";

fn search() -> EventSearch {
    EventSearch {
        lat: 0.0113,
        lng: 0.0581,
        from: "2026-12-23".into(),
        to: "2027-01-20".into(),
        km: 25,
    }
}

#[tokio::test(flavor = "current_thread")]
async fn the_search_asks_the_public_list_with_the_website_query_and_no_sign_in() {
    let (base, seen) = serve(HashMap::from([(QUERY, ok(SEARCH))])).await;
    let page = client(&base)
        .search_events(&search(), Page { limit: 50, offset: 0 })
        .await
        .expect("an answer");
    let request = seen.lock().expect("not poisoned")[0].clone();
    assert!(request.starts_with("GET /api/user/event/list?"), "{request}");
    assert!(
        !request.to_lowercase().contains("x-authentication"),
        "a public call sends no session token"
    );
    assert_eq!(page.total, Some(8));
    assert_eq!(page.received, 8);
}

#[tokio::test(flavor = "current_thread")]
async fn the_listed_events_are_read_and_online_ones_left_out() {
    let (base, _) = serve(HashMap::from([(QUERY, ok(SEARCH))])).await;
    let page = client(&base)
        .search_events(&search(), Page { limit: 50, offset: 0 })
        .await
        .expect("an answer");
    let ids: Vec<i64> = page.events.iter().map(|event| event.id).collect();
    // 700007 is online (left out); 700008 has no time zone, so it can't be placed and is counted, never named
    assert_eq!(ids, vec![700_001, 700_002, 700_003, 700_004, 700_005, 700_006]);
    assert_eq!(page.unreadable, 1);
    assert_eq!(page.received, 8, "all eight items count toward paging");
}

#[tokio::test(flavor = "current_thread")]
async fn fees_lotteries_capacity_places_and_entry_state_are_read() {
    let (base, _) = serve(HashMap::from([(QUERY, ok(SEARCH))])).await;
    let page = client(&base)
        .search_events(&search(), Page { limit: 50, offset: 0 })
        .await
        .expect("an answer");
    let alpha = &page.events[0];
    assert_eq!(alpha.store, "Store Alpha");
    assert_eq!(alpha.capacity, Some(64));
    assert!(alpha.open, "applicationOpen 1 is open now");
    assert!(!alpha.lottery);
    let fee = alpha.fee.as_ref().expect("a fee in euros");
    assert_eq!((fee.minor, fee.currency.as_str()), (600, "EUR"));
    let zero_fee = &page.events[1];
    assert_eq!(
        zero_fee.fee.as_ref().map(|fee| fee.minor),
        Some(0),
        "a zero fee is still a fee"
    );
    assert_eq!(
        zero_fee.fee.as_ref().map(|fee| fee.currency.as_str()),
        Some("EUR"),
        "the € sign reads as EUR"
    );
    let lowercase = &page.events[3];
    assert_eq!(
        lowercase.fee.as_ref().map(|fee| fee.currency.as_str()),
        Some("EUR"),
        "a lower-case code is read"
    );
    assert!(page.events[4].lottery, "is_arriving_first false is a lottery");
    assert_eq!(page.events[5].capacity, None, "a hidden capacity is no number");
    let place = alpha.place.expect("the store's place");
    assert_eq!((place.lat, place.lng), (0.0113, 0.0581));
}

#[tokio::test(flavor = "current_thread")]
async fn a_bad_item_is_counted_and_never_named() {
    let body = r#"{"success": {"event_list": [
        {"id": 9, "start_datetime": "2026-12-24T10:00:00", "timezone": "Europe/Madrid", "organizer_name": "Store Q"},
        {"id": "a-secret-looking-text", "start_datetime": 5}
    ], "total": 2}}"#;
    let (base, _) = serve(HashMap::from([(QUERY, ok(body))])).await;
    let page = client(&base)
        .search_events(&search(), Page { limit: 50, offset: 0 })
        .await
        .expect("an answer");
    assert_eq!(page.events.len(), 1);
    assert_eq!(page.unreadable, 1);
    assert_eq!(page.received, 2, "the bad item still counts toward paging");
}

#[tokio::test(flavor = "current_thread")]
async fn a_refused_search_is_an_error_not_an_empty_list() {
    let refused = Reply {
        status: 500,
        body: r#"{"error": {"code": 500}}"#.into(),
    };
    let (base, _) = serve(HashMap::from([(QUERY, refused)])).await;
    assert!(
        client(&base)
            .search_events(&search(), Page { limit: 50, offset: 0 })
            .await
            .is_err()
    );
}

/// A log sink the test reads back.
#[derive(Clone, Default)]
struct Sink(Arc<Mutex<Vec<u8>>>);

impl io::Write for Sink {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().expect("not poisoned").extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// The whole binary's log, captured by one global subscriber installed on first use. A scoped (`set_default`)
/// subscriber raced the other tests' threads: a call site they registered first could keep its cached "nobody
/// listens" answer, so the failed call's line was sometimes missing. A global one always listens, on every thread.
fn binary_log() -> &'static Sink {
    static SINK: OnceLock<Sink> = OnceLock::new();
    SINK.get_or_init(|| {
        let sink = Sink::default();
        let subscriber = tracing_subscriber::fmt()
            .with_max_level(tracing::Level::DEBUG)
            .with_ansi(false)
            .with_writer({
                let sink = sink.clone();
                move || sink.clone()
            })
            .finish();
        tracing::subscriber::set_global_default(subscriber).expect("the only global subscriber of this binary");
        tracing::callsite::rebuild_interest_cache();
        sink
    })
}

#[tokio::test(flavor = "current_thread")]
async fn the_query_is_never_logged_not_even_when_the_call_fails() {
    let sink = binary_log();
    // a distinctive place, so any leak of the query shows
    let far = EventSearch {
        lat: 41.4242,
        lng: 2.1717,
        ..search()
    };
    let (base, _) = serve(HashMap::new()).await;
    let _ = client(&base).search_events(&far, Page { limit: 50, offset: 0 }).await;
    let logged = String::from_utf8(sink.0.lock().expect("not poisoned").clone()).expect("utf-8");
    assert!(logged.contains("TCG+"), "the failed call is logged: {logged}");
    // the whole binary's log is checked: no test's call may log a query; the log's own timestamps carry today's date,
    // so the query's dates are checked by their parameter names
    for secret in [
        "41.4242",
        "2.1717",
        "current_lat",
        "current_lng",
        "start_date",
        "end_date",
        "distance",
    ] {
        assert!(!logged.contains(secret), "{secret} must not be logged: {logged}");
    }
}

/// Regression: a result with no series title goes by its own, as in the player's list; the series title wins.
#[tokio::test(flavor = "current_thread")]
async fn a_result_without_a_series_title_goes_by_its_own() {
    let body = r#"{"success":{"total":2,"event_list":[
        {"id":1,"title":"Treasure Cup Springfield ","start_datetime":"2027-01-02T09:00:00","timezone":"Europe/Paris"},
        {"id":2,"title":"One Piece Springfield","event_series_title":"Regionals","start_datetime":"2027-01-03T09:00:00",
         "timezone":"Europe/Paris"}]}}"#;
    let (base, _) = serve(HashMap::from([(QUERY, ok(body))])).await;
    let page = client(&base)
        .search_events(&search(), Page { limit: 50, offset: 0 })
        .await
        .expect("an answer");
    let titles: Vec<_> = page.events.iter().map(|e| e.series_title.as_deref()).collect();
    assert_eq!(titles, [Some("Treasure Cup Springfield"), Some("Regionals")]);
}
