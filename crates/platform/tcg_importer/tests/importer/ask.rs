/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 23:59:30.000000
+ Revised: 	2026/12/22 23:59:30.000000
*/

//! An import that a hand-made event of its day may be asks first (item 48): nothing is stored until the answer; a link
//! and a separate import make no extra TCG+ call; an event already stored is refreshed, never asked about.

use timtapper_events::{EventChange, EventStore, NewEvent, Source};
use timtapper_tcg_importer::ImportAnswer;

use crate::{MemQueue, Vault, event_routes, importer, server::serve, store, tcg, with_leader_deck};

/// The event 1001 (`DETAIL`) is on 2026-12-13; a hand-made event of that day is what the question is about.
fn hand_made_that_day(store: &std::cell::RefCell<timtapper_storage::SqliteStore>) -> i64 {
    let id = store
        .borrow_mut()
        .create_event(&NewEvent {
            name: "Typed by hand".into(),
            event_type: timtapper_events::EventType::from_key("locals").expect("a type"),
            date: "2026-12-13".into(),
            leader: None,
        })
        .expect("created")
        .id;
    store
        .borrow_mut()
        .update_event(
            id,
            &EventChange {
                notes: Some("my own notes".into()),
                ..EventChange::default()
            },
        )
        .expect("updated");
    id
}

#[tokio::test]
async fn a_same_day_hand_made_event_is_asked_about_and_nothing_is_stored() {
    let mut routes = event_routes(1001);
    routes.extend(with_leader_deck(1001));
    let (base, _) = serve(routes).await;
    let vault = Vault::default();
    let store = store();
    let manual = hand_made_that_day(&store);
    let mut importer = importer(tcg(&base), &vault, MemQueue::default());
    let answer = importer.import_asking(&store, 1001).await.expect("answered");
    let ImportAnswer::Ask(choice) = answer else {
        panic!("the import should ask");
    };
    assert_eq!(choice.tcg_plus_id, 1001);
    assert_eq!(choice.candidates.len(), 1);
    assert_eq!(choice.candidates[0].event.id, manual);
    assert_eq!(
        store.borrow().events().expect("reads").len(),
        1,
        "nothing stored before the answer"
    );
}

#[tokio::test]
async fn a_link_merges_into_the_hand_made_event_with_no_extra_tcg_call() {
    let mut routes = event_routes(1001);
    routes.extend(with_leader_deck(1001));
    let (base, seen) = serve(routes).await;
    let vault = Vault::default();
    let store = store();
    let manual = hand_made_that_day(&store);
    let mut importer = importer(tcg(&base), &vault, MemQueue::default());
    importer.import_asking(&store, 1001).await.expect("asked");
    let calls = seen.lock().expect("seen").len();
    let before = importer.link(&store, 1001, manual).await.expect("linked");
    assert_eq!(seen.lock().expect("seen").len(), calls, "the answer makes no TCG+ call");
    assert_eq!(before.event.id, manual);
    let merged = store.borrow().event(manual).expect("reads");
    assert_eq!(merged.source, Source::TcgPlus);
    assert_eq!(merged.tcg_plus_event_id, Some(1001));
    assert_eq!(merged.notes, "my own notes");
    assert_eq!(store.borrow().events().expect("reads").len(), 1, "one event, not two");
}

#[tokio::test]
async fn keep_both_imports_a_new_event_beside_the_hand_made_one() {
    let mut routes = event_routes(1001);
    routes.extend(with_leader_deck(1001));
    let (base, seen) = serve(routes).await;
    let vault = Vault::default();
    let store = store();
    hand_made_that_day(&store);
    let mut importer = importer(tcg(&base), &vault, MemQueue::default());
    importer.import_asking(&store, 1001).await.expect("asked");
    let calls = seen.lock().expect("seen").len();
    let done = importer.import_new(&store, 1001).await.expect("imported");
    assert!(done.created);
    assert_eq!(seen.lock().expect("seen").len(), calls, "keep both makes no TCG+ call");
    assert_eq!(store.borrow().events().expect("reads").len(), 2);
}

#[tokio::test]
async fn an_event_already_stored_is_refreshed_and_never_asked_about() {
    let mut routes = event_routes(1001);
    routes.extend(with_leader_deck(1001));
    let (base, _) = serve(routes).await;
    let vault = Vault::default();
    let store = store();
    let mut importer = importer(tcg(&base), &vault, MemQueue::default());
    importer.import_one(&store, 1001).await.expect("imported");
    hand_made_that_day(&store);
    let answer = importer.import_asking(&store, 1001).await.expect("answered");
    assert!(
        matches!(answer, ImportAnswer::Stored(done) if !done.created),
        "refreshed, not asked"
    );
}
