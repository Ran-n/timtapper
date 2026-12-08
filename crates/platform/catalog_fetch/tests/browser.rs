/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:20.968235
+ Revised: 	2026/12/08 03:37:40.626836
*/

//! On the web downloaded portraits live in local storage: one saved is read back whole, and a code that is no card
//! code is refused. Runs in headless Chrome (see docs/development.md, "The Rust rewrite").

#![cfg(target_arch = "wasm32")]

use timtapper_catalog_fetch::{BrowserPortraits, PortraitFolder};
use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test]
fn a_saved_portrait_is_read_back_whole() {
    let portraits = BrowserPortraits;
    assert!(!portraits.has("OP99-001"));
    portraits.save("OP99-001", &[0, 1, 2, 255]).expect("saved");
    assert!(portraits.has("OP99-001"));
    assert_eq!(portraits.read("OP99-001"), Some(vec![0, 1, 2, 255]));
    assert!(portraits.save("../evil", b"x").is_err());
}
