/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:22.756644
+ Revised: 	2026/12/08 06:37:27.789902
*/

//! On the web the values live in local storage: one written is read back by a new `Prefs`. Runs in headless Chrome
//! (see docs/development.md, "The Rust rewrite").

#![cfg(target_arch = "wasm32")]

use timtapper_prefs::Prefs;
use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test]
fn a_value_is_there_for_the_next_page() {
    let mut prefs = Prefs::open().expect("local storage");
    prefs.set("test_key", "remembered").expect("written");
    assert_eq!(
        Prefs::open().expect("again").get("test_key").as_deref(),
        Some("remembered")
    );
    assert_eq!(prefs.get("missing_key"), None);
}

#[wasm_bindgen_test]
fn the_python_app_s_values_are_read_from_local_storage() {
    let storage = web_sys::window().unwrap().local_storage().unwrap().unwrap();
    for (key, _) in timtapper_prefs::legacy::CARRIED {
        storage.remove_item(key).unwrap();
    }
    assert_eq!(timtapper_prefs::legacy::read_web(), Ok(None));
    // as the plugin wrote them: each value JSON-encoded
    storage.set_item("flutter.timtapper.lang", "\"es\"").unwrap();
    storage.set_item("flutter.timtapper.palette", "\"nord\"").unwrap();
    let found = timtapper_prefs::legacy::read_web().expect("readable").expect("found");
    assert_eq!(found.get("flutter.timtapper.lang").map(String::as_str), Some("es"));
    assert_eq!(found.get("flutter.timtapper.palette").map(String::as_str), Some("nord"));
    assert_eq!(found.get("flutter.timtapper.theme"), None);
    for (key, _) in timtapper_prefs::legacy::CARRIED {
        storage.remove_item(key).unwrap();
    }
}
