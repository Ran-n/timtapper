/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 03:42:16.281696
+ Revised: 	2026/12/23 03:42:18.053346
*/

//! The inline Undo of an event-menu merge (item 58): offered on the event screen the merge landed on.

use timtapper_ui_shared::test_support::Setup;

use crate::fake::{Scene, Show, page};

#[test]
fn the_inline_undo_of_a_menu_merge_is_offered_in_english() {
    let html = page(Scene::default(), Show::Undo, Setup::new());
    assert!(html.contains("data-testid=\"event-undo-merge\""), "{html}");
    assert!(html.contains("Undo merge"), "{html}");
}
