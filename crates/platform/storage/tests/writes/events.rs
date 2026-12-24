/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:39:26.869196
+ Revised: 	2026/12/25 00:04:28.166460
*/

//! Adding, changing and deleting events.

use timtapper_events::{EventChange, EventField, EventStore, Refusal};

use crate::harness::{LEADERS, fresh, kind, new_event, refusal, sample_event};

#[test]
fn an_event_is_created_trimmed_and_read_back() {
    let (_dir, mut store) = fresh();
    let ev = store
        .create_event(&new_event("  Regionals  ", "regional", "2026-09-01", Some(LEADERS[0])))
        .expect("created");
    assert_eq!(ev.name, "Regionals");
    assert_eq!(ev.event_type, kind("regional"));
    assert_eq!(ev.leader.as_ref().map(|l| l.code.as_str()), Some(LEADERS[0]));
    assert!(ev.rounds.is_empty());
    assert_eq!(store.event(ev.id).expect("reads"), ev);
    let none = store
        .create_event(&new_event("Test", "testing", "2026-09-01", None))
        .expect("created");
    assert_eq!(none.leader, None);
}

#[test]
fn a_bad_new_event_is_refused_and_nothing_is_written() {
    let (_dir, mut store) = fresh();
    let long = "x".repeat(121);
    let cases = [
        (new_event("   ", "locals", "2026-01-01", None), Refusal::NameRequired),
        (
            new_event("x", "locals", "2026-01-01", Some("OP99-999")),
            Refusal::UnknownLeader("OP99-999".into()),
        ),
        (new_event("x", "locals", "2026-02-30", None), Refusal::InvalidDate),
        (new_event(&long, "locals", "2026-01-01", None), Refusal::NameTooLong),
    ];
    for (new, expected) in cases {
        assert_eq!(refusal(store.create_event(&new)), expected);
    }
    assert!(store.events().expect("reads").is_empty());
}

#[test]
fn a_store_past_its_limit_is_refused_and_the_event_keeps_the_one_it_had() {
    let (_dir, mut store) = fresh();
    let ev = sample_event(&mut store);
    let set = |name: &str| EventChange {
        store: Some(name.into()),
        ..EventChange::default()
    };
    store.update_event(ev.id, &set("Sample Cards")).expect("saved");
    let too_long = "x".repeat(timtapper_events::STORE_MAX + 1);
    assert_eq!(
        refusal(store.update_event(ev.id, &set(&too_long))),
        Refusal::StoreTooLong
    );
    assert_eq!(store.event(ev.id).expect("reads").store, "Sample Cards");
}

#[test]
fn the_list_is_newest_first() {
    let (_dir, mut store) = fresh();
    let old = store
        .create_event(&new_event("old", "locals", "2026-01-01", None))
        .expect("old");
    let new = store
        .create_event(&new_event("new", "locals", "2026-06-01", None))
        .expect("new");
    let later = store
        .create_event(&new_event("later", "locals", "2026-06-01", None))
        .expect("later");
    let ids: Vec<i64> = store.events().expect("reads").iter().map(|e| e.id).collect();
    assert_eq!(ids, [later.id, new.id, old.id]);
}

#[test]
fn fields_change_and_clear() {
    let (_dir, mut store) = fresh();
    let ev = sample_event(&mut store);
    let change = EventChange {
        name: Some("Renamed".into()),
        event_type: Some(kind("national")),
        date: Some("2026-02-02".into()),
        leader: Some(Some(LEADERS[2].into())),
        ..EventChange::default()
    };
    let ev = store.update_event(ev.id, &change).expect("updated");
    assert_eq!(
        (ev.name.as_str(), ev.event_type, ev.date.as_str()),
        ("Renamed", kind("national"), "2026-02-02")
    );
    assert_eq!(ev.leader.map(|l| l.code), Some(LEADERS[2].into()));
    let notes = EventChange {
        notes: Some("good run".into()),
        ..EventChange::default()
    };
    assert_eq!(store.update_event(ev.id, &notes).expect("notes").notes, "good run");
    let no_leader = EventChange {
        leader: Some(None),
        ..EventChange::default()
    };
    assert_eq!(store.update_event(ev.id, &no_leader).expect("cleared").leader, None);
}

#[test]
fn a_missing_event_is_refused() {
    let (_dir, mut store) = fresh();
    let rename = EventChange {
        name: Some("x".into()),
        ..EventChange::default()
    };
    assert_eq!(
        refusal(store.update_event(999_999, &rename)),
        Refusal::EventNotFound(999_999)
    );
    assert_eq!(refusal(store.event(999_999)), Refusal::EventNotFound(999_999));
    assert_eq!(refusal(store.delete_event(999_999)), Refusal::EventNotFound(999_999));
}

#[test]
fn deleting_an_event_takes_its_rounds_and_games() {
    let (_dir, mut store) = fresh();
    let ev = sample_event(&mut store);
    store.delete_event(ev.id).expect("deleted");
    assert_eq!(refusal(store.event(ev.id)), Refusal::EventNotFound(ev.id));
    let bytes = store.to_bytes().expect("serializes");
    let mut check = rusqlite::Connection::open_in_memory().expect("sqlite");
    check
        .deserialize_read_exact(rusqlite::MAIN_DB, bytes.as_slice(), bytes.len(), true)
        .expect("loads");
    let left: i64 = check
        .query_row(
            "SELECT (SELECT COUNT(*) FROM \"match\") + (SELECT COUNT(*) FROM game)",
            [],
            |r| r.get(0),
        )
        .expect("counts");
    assert_eq!(left, 0);
}

#[test]
fn a_name_of_exactly_the_limit_is_kept() {
    let (_dir, mut store) = fresh();
    let ev = sample_event(&mut store);
    let change = EventChange {
        name: Some("x".repeat(120)),
        ..EventChange::default()
    };
    assert_eq!(store.update_event(ev.id, &change).expect("kept").name, "x".repeat(120));
}

#[test]
fn the_set_and_dropped_flag_change() {
    let (_dir, mut store) = fresh();
    let ev = sample_event(&mut store);
    let change = EventChange {
        set_code: Some(Some("ST36".into())),
        dropped: Some(true),
        finished: None,
        ..EventChange::default()
    };
    let ev = store.update_event(ev.id, &change).expect("set");
    assert_eq!((ev.set_code.as_deref(), ev.dropped), (Some("ST36"), true));
    let clear = EventChange {
        set_code: Some(None),
        ..EventChange::default()
    };
    assert_eq!(store.update_event(ev.id, &clear).expect("cleared").set_code, None);
    let unknown = EventChange {
        set_code: Some(Some("OP99".into())),
        ..EventChange::default()
    };
    let refused = refusal(store.update_event(ev.id, &unknown));
    assert_eq!(refused.to_string(), "unknown set \"OP99\"");
}

#[test]
fn a_refused_change_leaves_every_field_as_it_was() {
    let (_dir, mut store) = fresh();
    let before = sample_event(&mut store);
    let change = EventChange {
        name: Some("Changed".into()),
        notes: Some("changed".into()),
        leader: Some(Some("OP99-999".into())),
        ..EventChange::default()
    };
    refusal(store.update_event(before.id, &change));
    assert_eq!(store.event(before.id).expect("reads"), before);
}

#[test]
fn a_hand_finish_and_reopen_are_marked_and_read_back() {
    let (_dir, mut store) = fresh();
    let id = store
        .create_event(&new_event("Locals", "locals", "2026-12-01", None))
        .expect("created")
        .id;
    let finished = EventChange {
        finished: Some(true),
        ..EventChange::default()
    };
    assert!(store.update_event(id, &finished).expect("finished").finished);
    let reopened = EventChange {
        finished: Some(false),
        ..EventChange::default()
    };
    let event = store.update_event(id, &reopened).expect("reopened");
    assert!(!event.finished);
    assert!(
        event.user_set.contains(&EventField::Finished),
        "a hand reopen is the person's"
    );
}

#[test]
fn the_day_rule_finishes_past_open_events_once_and_not_a_reopened_one() {
    let (_dir, mut store) = fresh();
    let past = store
        .create_event(&new_event("Past", "locals", "2000-01-01", None))
        .expect("past")
        .id;
    let later = store
        .create_event(&new_event("Later", "locals", "2099-01-01", None))
        .expect("later")
        .id;
    let reopened = store
        .create_event(&new_event("Reopened", "locals", "2000-01-02", None))
        .expect("reopened")
        .id;
    finish_then_reopen(&mut store, reopened);
    assert_eq!(
        store.finish_past_events("2026-12-22").expect("day rule"),
        1,
        "only Past closes"
    );
    assert_eq!(
        store.finish_past_events("2026-12-22").expect("again"),
        0,
        "running it twice changes nothing"
    );
    assert!(store.event(past).expect("past").finished);
    assert!(
        !store.event(later).expect("later").finished,
        "a future event stays open"
    );
    assert!(
        !store.event(reopened).expect("reopened").finished,
        "a hand reopen is kept"
    );
}

/// Finishes event `id` by hand, then reopens it by hand: both are the person's marks.
fn finish_then_reopen(store: &mut timtapper_storage::SqliteStore, id: i64) {
    let close = EventChange {
        finished: Some(true),
        ..EventChange::default()
    };
    store.update_event(id, &close).expect("closed by hand");
    let open = EventChange {
        finished: Some(false),
        ..EventChange::default()
    };
    store.update_event(id, &open).expect("reopened by hand");
}
