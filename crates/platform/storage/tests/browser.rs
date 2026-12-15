/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:39:26.667642
+ Revised: 	2026/12/16 00:34:30.884121
*/

//! On the web the database lives in memory and its bytes in IndexedDB: a write saved with `keep` is there
//! after a reload. Runs in headless Chrome (see docs/development.md, "Tests").

#![cfg(target_arch = "wasm32")]

use futures_util::FutureExt;
use timtapper_events::{EventStore, EventType, NewEvent, StoreError};
use timtapper_storage::browser::{self, BrowserStoreError, Claim};
use timtapper_storage::{SharedStore, SqliteStore};
use wasm_bindgen::prelude::*;
use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

wasm_bindgen_test_configure!(run_in_browser);

/// The database's current revision, as a save from this page must name it (0 before any save).
async fn revision_now() -> u64 {
    browser::load().await.expect("loads").map_or(0, |saved| saved.revision)
}

/// A database holding one event, as bytes.
fn one_event_bytes(name: &str) -> Vec<u8> {
    let mut store = SqliteStore::create_in_memory().expect("a fresh database");
    let new = NewEvent {
        name: name.into(),
        event_type: EventType::from_key("locals").expect("known"),
        date: "2026-12-02".into(),
        leader: None,
    };
    store.create_event(&new).expect("created");
    store.to_bytes().expect("bytes")
}

#[wasm_bindgen_test]
async fn a_saved_write_is_there_after_a_reload() {
    let bytes = one_event_bytes("Saved locals");
    let revision = browser::save(&bytes, revision_now().await).await.expect("saved");
    let saved = browser::load().await.expect("loads").expect("saved bytes");
    assert_eq!(saved.revision, revision, "the revision saved is the one loaded");
    let reloaded = SqliteStore::from_bytes(&saved.bytes).expect("opens");
    let names: Vec<String> = reloaded.events().expect("reads").into_iter().map(|e| e.name).collect();
    assert_eq!(names, ["Saved locals"]);
}

#[wasm_bindgen_test]
async fn a_save_from_a_copy_another_tab_has_since_saved_is_refused() {
    let base = revision_now().await;
    let first = browser::save(&one_event_bytes("First tab"), base)
        .await
        .expect("the first save goes through");
    let stale = browser::save(&one_event_bytes("Second tab"), base).await;
    assert!(
        matches!(stale, Err(BrowserStoreError::Stale(found)) if found == first),
        "a save from an old revision is refused and names the revision found: {stale:?}"
    );
    let saved = browser::load().await.expect("loads").expect("saved bytes");
    assert_eq!(saved.revision, first, "the refused save wrote nothing");
    let names: Vec<String> = SqliteStore::from_bytes(&saved.bytes)
        .expect("opens")
        .events()
        .expect("reads")
        .into_iter()
        .map(|e| e.name)
        .collect();
    assert_eq!(names, ["First tab"], "the first tab's change is what is kept");
}

/// Asks for the database's lock from the page's script, as another tab would, and reports whether it was free.
#[wasm_bindgen(inline_js = r#"
export function lock_is_free(name) {
  return navigator.locks.request(name, { ifAvailable: true }, (lock) => lock !== null);
}
"#)]
extern "C" {
    #[wasm_bindgen(catch)]
    fn lock_is_free(name: &str) -> Result<js_sys::Promise, JsValue>;
}

#[wasm_bindgen_test]
async fn the_first_page_holds_the_lock_and_another_request_finds_it_taken() {
    assert_eq!(browser::claim_writer().await.expect("claims"), Claim::Held);
    let free = wasm_bindgen_futures::JsFuture::from(lock_is_free("timtapper-database").expect("requests"))
        .await
        .expect("answers");
    assert_eq!(
        free.as_bool(),
        Some(false),
        "a second tab would be refused while this one holds the lock"
    );
    assert_eq!(
        browser::claim_writer().await.expect("claims again"),
        Claim::Held,
        "one claim per page"
    );
}

/// A new event called `name`, for a write made through [`SharedStore`].
fn new_event(name: &str) -> NewEvent {
    NewEvent {
        name: name.into(),
        event_type: EventType::from_key("locals").expect("known"),
        date: "2026-12-02".into(),
        leader: None,
    }
}

#[wasm_bindgen_test]
async fn two_quick_saves_in_one_tab_both_land() {
    let mut store = SharedStore::new(SqliteStore::create_in_memory().expect("a fresh database"));
    store.loaded_at(revision_now().await);
    store.create_event(&new_event("First write")).expect("created");
    // the first save starts and waits on IndexedDB; the next write and its save come while it is in flight
    let page = store.clone();
    let mut first = Box::pin(async move { page.keep().await });
    assert!(
        first.as_mut().now_or_never().is_none(),
        "the first save is still in flight"
    );
    store.create_event(&new_event("Second write")).expect("created");
    // both saves are waited on together: the second queues behind the first, which must run to its end
    let (first, second) = futures_util::future::join(first, store.keep()).await;
    assert!(first.is_ok(), "the first save landed: {first:?}");
    assert!(
        second.is_ok(),
        "the second save landed too, not refused as stale: {second:?}"
    );
    let saved = browser::load().await.expect("loads").expect("saved bytes");
    let mut names: Vec<String> = SqliteStore::from_bytes(&saved.bytes)
        .expect("opens")
        .events()
        .expect("reads")
        .into_iter()
        .map(|e| e.name)
        .collect();
    names.sort();
    assert_eq!(
        names,
        ["First write", "Second write"],
        "both writes are in the browser's copy"
    );
}

#[wasm_bindgen_test]
async fn a_save_whose_caller_stops_waiting_still_records_its_revision() {
    let mut store = SharedStore::new(SqliteStore::create_in_memory().expect("a fresh database"));
    store.loaded_at(revision_now().await);
    store.create_event(&new_event("Dropped caller")).expect("created");
    // the caller stops waiting while the save is in flight: the save must still run to its end
    assert!(
        store.clone().keep().now_or_never().is_none(),
        "the save is still in flight when its caller is dropped"
    );
    store.create_event(&new_event("Later write")).expect("created");
    store
        .keep()
        .await
        .expect("the next save is not refused: the dropped save recorded its revision");
    let saved = browser::load().await.expect("loads").expect("saved bytes");
    let mut names: Vec<String> = SqliteStore::from_bytes(&saved.bytes)
        .expect("opens")
        .events()
        .expect("reads")
        .into_iter()
        .map(|e| e.name)
        .collect();
    names.sort();
    assert_eq!(names, ["Dropped caller", "Later write"]);
}

#[wasm_bindgen_test]
async fn a_tab_another_tab_saved_past_stops_saving_and_is_told_once() {
    let mut mine = SharedStore::new(SqliteStore::create_in_memory().expect("a fresh database"));
    let base = revision_now().await;
    mine.loaded_at(base);
    mine.create_event(&new_event("My change")).expect("created");
    browser::save(&one_event_bytes("Other tab"), base)
        .await
        .expect("the other tab saves first");
    assert!(
        matches!(mine.keep().await, Err(StoreError::Stale)),
        "the first save after another tab's is refused as stale"
    );
    mine.create_event(&new_event("Later change")).expect("created");
    assert!(
        matches!(mine.keep().await, Err(StoreError::Stale)),
        "a later change is not written, and its keep says so again (the notice is shown once by the caller)"
    );
    let saved = browser::load().await.expect("loads").expect("saved bytes");
    let names: Vec<String> = SqliteStore::from_bytes(&saved.bytes)
        .expect("opens")
        .events()
        .expect("reads")
        .into_iter()
        .map(|e| e.name)
        .collect();
    assert_eq!(names, ["Other tab"], "this tab overwrote nothing");
}
