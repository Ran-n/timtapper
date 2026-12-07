/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:22.756644
+ Revised: 	2026/12/05 22:26:55.067689
*/

//! On the web the values live in local storage: one written is read back by a new `Prefs`. Runs in headless Chrome
//! (see docs/DEVELOPMENT.md, "The Rust rewrite").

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
