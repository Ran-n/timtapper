/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/20 02:24:00.654698
+ Revised: 	2026/12/20 02:24:00.654698
*/

//! The set list when the catalogue can't be read: the event's own set still shows, the catalogue's other sets don't,
//! and the event itself still opens.

use timtapper_catalog::LeaderStore;
use timtapper_events::{EventChange, EventStore};
use timtapper_ui_shared::test_support::Unreadable;

use crate::harness::{leaders, page};

#[test]
fn a_catalogue_that_cannot_be_read_still_offers_only_the_events_own_set() {
    let fixture = Unreadable::new();
    let mut store = fixture.setup.store.clone();
    store.upsert_leaders(&leaders()).expect("the catalogue is stored");
    store
        .update_event(
            fixture.id,
            &EventChange {
                set_code: Some(Some("OP05".into())),
                ..EventChange::default()
            },
        )
        .expect("the set is stored");
    let before = page(&fixture.setup, fixture.id);
    assert!(before.contains("OP01") && before.contains("OP05"), "{before}");
    fixture.break_leaders();
    let after = page(&fixture.setup, fixture.id);
    assert!(after.contains("OP05"), "the event's own set still shows: {after}");
    assert!(!after.contains("OP01"), "the catalogue's sets can't be read: {after}");
    assert!(
        !after.contains("data-testid=\"read-error\""),
        "the event still opens: {after}"
    );
}
