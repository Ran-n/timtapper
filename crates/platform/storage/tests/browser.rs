/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:39:26.667642
+ Revised: 	2026/12/15 11:36:57.899561
*/

//! On the web the database lives in memory and its bytes in IndexedDB: a write saved with `persist` is there
//! after a reload. Runs in headless Chrome (see docs/DEVELOPMENT.md, "The Rust rewrite").

#![cfg(target_arch = "wasm32")]

use timtapper_events::{EventStore, EventType, NewEvent};
use timtapper_storage::{SqliteStore, browser};
use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test]
async fn a_saved_write_is_there_after_a_reload() {
    let mut store = SqliteStore::create_in_memory().expect("a fresh database");
    let new = NewEvent {
        name: "Saved locals".into(),
        event_type: EventType::from_key("locals").expect("known"),
        date: "2026-12-02".into(),
        leader: None,
    };
    store.create_event(&new).expect("created");
    let bytes = store.to_bytes().expect("bytes");
    browser::save(&bytes).await.expect("saved");
    drop(store);
    let bytes = browser::load().await.expect("loads").expect("saved bytes");
    let reloaded = SqliteStore::from_bytes(&bytes).expect("opens");
    let names: Vec<String> = reloaded.events().expect("reads").into_iter().map(|e| e.name).collect();
    assert_eq!(names, ["Saved locals"]);
}
