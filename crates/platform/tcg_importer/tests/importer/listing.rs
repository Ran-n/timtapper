/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 15:15:17.715569
+ Revised: 	2026/12/25 00:04:28.304884
*/

//! The player's list: entered and past events once each, each marked when stored, paged to the end.

use timtapper_events::EventStore;
use timtapper_tcg_importer::Queue;

use crate::{
    MemQueue, Vault, importer, list_routes, played,
    server::{Route, ok, serve},
    store, tcg,
};

#[tokio::test]
async fn the_list_holds_each_event_once_and_marks_the_stored_ones() {
    let (base, seen) = serve(list_routes().into_iter().chain(played(1002)).collect()).await;
    let vault = Vault::default();
    *vault.0.borrow_mut() = Some("a-token".into());
    let store = store();
    let mut importer = importer(tcg(&base), &vault, MemQueue::default());
    importer.import_one(&store, 1002).await.expect("imported");
    let listed = importer.listing(&store).await.expect("listed");
    let ids: Vec<(i64, bool)> = listed.iter().map(|l| (l.id, l.imported)).collect();
    assert_eq!(
        ids,
        [(2001, false), (1001, false), (1002, true)],
        "entered first, then past"
    );
    assert!(listed[2].series_title.is_some(), "the series title is read");
    assert_eq!(
        seen.lock()
            .expect("not poisoned")
            .iter()
            .filter(|r| r.contains("selected_tab=3"))
            .count(),
        1
    );
}

/// Three pages of 50 past events (the same ids on each: the list keeps each once) and an empty entered tab.
fn paged_routes() -> Vec<Route> {
    let events: Vec<String> = (0..50)
        .map(|n| {
            format!(
                r#"{{"id":{},"start_datetime":"2026-12-13 10:00:00","timezone":"Asia/Tokyo"}}"#,
                5000 + n
            )
        })
        .collect();
    let page = format!(r#"{{"success":{{"events":[{}],"total":120}}}}"#, events.join(","));
    let past = "/api/user/my/event?selected_tab=3&game_title_id=4&past_event_display_flg=1&limit=50&offset=";
    vec![
        (
            "/api/user/my/event?selected_tab=1".into(),
            vec![ok(r#"{"success":{"events":[],"total":0}}"#)],
        ),
        (format!("{past}0"), vec![ok(&page)]),
        (format!("{past}50"), vec![ok(&page)]),
        (format!("{past}100"), vec![ok(&page)]),
    ]
}

#[tokio::test]
async fn a_full_page_asks_for_the_next_until_the_total_is_reached() {
    let (base, seen) = serve(paged_routes()).await;
    let vault = Vault::default();
    *vault.0.borrow_mut() = Some("a-token".into());
    let store = store();
    let mut importer = importer(tcg(&base), &vault, MemQueue::default());
    let listed = importer.listing(&store).await.expect("listed");
    assert_eq!(listed.len(), 50, "the same 50 ids on each page are kept once");
    assert_eq!(
        seen.lock()
            .expect("not poisoned")
            .iter()
            .filter(|r| r.contains("selected_tab=3"))
            .count(),
        3
    );
}

#[tokio::test]
async fn an_entry_with_its_own_id_is_listed_as_its_event() {
    let entered = r#"{"success":{"events":[{"id":900,"event_id":1002,"event_series_title":2026}],"total":1}}"#;
    let routes = vec![
        ("/api/user/my/event?selected_tab=1".into(), vec![ok(entered)]),
        (
            "/api/user/my/event?selected_tab=3".into(),
            vec![ok(r#"{"success":{"events":[],"total":0}}"#)],
        ),
    ];
    let (base, _) = serve(routes.into_iter().chain(played(1002)).collect()).await;
    let vault = Vault::default();
    *vault.0.borrow_mut() = Some("a-token".into());
    let store = store();
    let mut importer = importer(tcg(&base), &vault, MemQueue::default());
    importer.import_one(&store, 1002).await.expect("imported");
    let listed = importer.listing(&store).await.expect("listed");
    let ids: Vec<(i64, bool)> = listed.iter().map(|l| (l.id, l.imported)).collect();
    assert_eq!(ids, [(1002, true)], "the event's id, not the entry's 900");
    assert_eq!(
        listed[0].series_title.as_deref(),
        Some("2026"),
        "a title sent as a number is read"
    );
}

#[test]
fn the_queue_text_keeps_its_order_and_skips_what_isnt_a_number() {
    assert_eq!(timtapper_tcg_importer::encode_ids(&[3, 1, 2]), "3,1,2");
    assert_eq!(timtapper_tcg_importer::decode_ids(" 3, x,1,,2 "), [3, 1, 2]);
    assert!(timtapper_tcg_importer::decode_ids("").is_empty());
}

#[tokio::test]
async fn a_listing_read_page_by_page_gives_the_same_list_as_one_read() {
    use timtapper_tcg_importer::{ListingJob, finish_listing};

    let (base, _) = serve(list_routes()).await;
    let vault = Vault::default();
    *vault.0.borrow_mut() = Some("a-token".into());
    let store = store();
    let mut importer = importer(tcg(&base), &vault, MemQueue::default());
    let mut job = ListingJob::new();
    let mut pages = 0;
    while !importer.list_page(&mut job).await.expect("a page") {
        pages += 1;
    }
    let paged_list = finish_listing(&store, job.into_events()).expect("listed");
    let whole = importer.listing(&store).await.expect("listed");
    let ids = |list: &[timtapper_tcg_importer::Listing]| list.iter().map(|l| l.id).collect::<Vec<_>>();
    assert_eq!(ids(&paged_list), ids(&whole));
    assert!(pages >= 1, "the first page is not the last one of the list");
}

#[tokio::test]
async fn the_entered_first_page_is_read_as_one_call() {
    let (base, seen) = serve(list_routes()).await;
    let vault = Vault::default();
    *vault.0.borrow_mut() = Some("a-token".into());
    let mut importer = importer(tcg(&base), &vault, MemQueue::default());
    let events = importer.entered_first_page().await.expect("read");
    let ids: Vec<i64> = events.iter().map(|event| event.id).collect();
    assert_eq!(ids, vec![2001], "the entered tab only (the past one is not read)");
    let calls = seen.lock().expect("seen");
    assert_eq!(calls.len(), 1, "one call, no paging: {calls:?}");
}

#[tokio::test]
async fn import_all_sets_aside_an_event_a_hand_made_one_of_its_day_may_be() {
    let (base, _seen) = serve(list_routes()).await;
    let vault = Vault::default();
    *vault.0.borrow_mut() = Some("a-token".into());
    let store = store();
    let queue = MemQueue::default();
    let mut importer = importer(tcg(&base), &vault, queue.clone());
    let listed = importer.listing(&store).await.expect("listed");
    hand_made_on(&store, &day_of(&listed, 2001));
    let queued = importer.queue_unimported(&store).await.expect("queued");
    assert_eq!(importer.checking(), &[2001], "set aside, not imported");
    assert_eq!(
        importer.progress().checking,
        1,
        "the run line counts the set-aside event"
    );
    assert_eq!(queue.load_check(), vec![2001], "the check list is kept");
    assert!(!queue.load().contains(&2001), "not in the queue");
    assert_eq!(
        queued, 2,
        "1001 and 1002 are queued: nothing of their days is hand-made"
    );
    assert_eq!(
        store.borrow().events().expect("reads").len(),
        1,
        "nothing imported by the run: only the hand-made event"
    );
}

/// The day (`YYYY-MM-DD`) TCG+ gives event `id` in the listing.
fn day_of(listed: &[timtapper_tcg_importer::Listing], id: i64) -> String {
    listed
        .iter()
        .find(|event| event.id == id)
        .and_then(|event| event.start.clone())
        .expect("the event has a start")
        .chars()
        .take(10)
        .collect()
}

/// A hand-made event on `day`: an event of that day is set aside by Import all.
fn hand_made_on(store: &std::cell::RefCell<impl EventStore>, day: &str) {
    store
        .borrow_mut()
        .create_event(&timtapper_events::NewEvent {
            name: "Typed by hand".into(),
            event_type: timtapper_events::EventType::from_key("locals").expect("a type"),
            date: day.to_owned(),
            leader: None,
        })
        .expect("created");
}
