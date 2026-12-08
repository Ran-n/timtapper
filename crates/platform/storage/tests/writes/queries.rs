/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:39:27.113226
+ Revised: 	2026/12/02 21:15:27.503871
*/

//! What the new-event form asks: the names of a type, and the leader to start with.

use timtapper_events::EventStore;

use crate::harness::{LEADERS, fresh, kind, new_event, sample_event};

#[test]
fn names_of_a_type_leave_out_the_one_asked() {
    let (_dir, mut store) = fresh();
    sample_event(&mut store);
    let other = store
        .create_event(&new_event("Local #2", "locals", "2026-01-01", None))
        .expect("other");
    store
        .create_event(&new_event("Testing #1", "testing", "2026-01-01", None))
        .expect("testing");
    let mut names = store.names_of_type(kind("locals"), None).expect("names");
    names.sort();
    assert_eq!(names, ["Local #2", "Sunday locals"]);
    assert_eq!(
        store.names_of_type(kind("locals"), Some(other.id)).expect("names"),
        ["Sunday locals"]
    );
    assert!(store.names_of_type(kind("regional"), None).expect("names").is_empty());
}

#[test]
fn the_last_used_leader_is_the_latest_events() {
    let (_dir, mut store) = fresh();
    assert_eq!(store.last_used_leader().expect("reads"), None);
    store
        .create_event(&new_event("a", "locals", "2026-01-01", Some(LEADERS[1])))
        .expect("a");
    store
        .create_event(&new_event("b", "locals", "2026-03-01", Some(LEADERS[2])))
        .expect("b");
    store
        .create_event(&new_event("c", "locals", "2026-04-01", None))
        .expect("c");
    assert_eq!(
        store.last_used_leader().expect("reads").map(|l| l.code),
        Some(LEADERS[2].into())
    );
}
