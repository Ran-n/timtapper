/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/13 22:32:19.188909
+ Revised: 	2026/12/13 23:01:17.837751
*/

//! The start page every webview loads.

use super::INDEX;

/// Where `part` starts in the page; it must be there.
fn at(part: &str) -> usize {
    INDEX
        .find(part)
        .unwrap_or_else(|| panic!("the start page has no {part:?}"))
}

#[test]
fn the_stand_ins_run_before_dioxus_scripts() {
    // Android 11's WebView 83 has no FinalizationRegistry or WeakRef: without the stand-in Dioxus runs no edits and the app
    // shows unstyled and empty. It has to be defined before the interpreter (module loader, custom head) runs.
    let shim = at("window.FinalizationRegistry=class{register(){}unregister(){return false}}");
    assert!(
        INDEX[..shim].contains(r#"if(typeof FinalizationRegistry==="undefined")"#),
        "a real one is kept"
    );
    let weak = at("window.WeakRef=class{constructor(t){this.t=t}deref(){return this.t}}");
    assert!(
        INDEX[..weak].contains(r#"if(typeof WeakRef==="undefined")"#),
        "a real one is kept"
    );
    for stand_in in [shim, weak] {
        assert!(stand_in < at("<!-- CUSTOM HEAD -->"));
        assert!(stand_in < at("<!-- MODULE LOADER -->"));
    }
}
