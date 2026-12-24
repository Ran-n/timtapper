/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:27.232295
+ Revised: 	2026/12/25 00:04:28.198334
*/

//! The leader catalogue's tables: installing the bundled list, updating it, release days, and the picker's order.

use std::collections::BTreeMap;

use timtapper_catalog::{Bundled, LeaderRecord, LeaderStore, Upserted, install_bundled};

use crate::harness::{LEADERS, fresh, sample_event};

const BUNDLED: &str = include_str!("../../../../../assets/data/leaders.json");

fn record(code: &str, name: &str, set_name: Option<&str>, colors: &[&str]) -> LeaderRecord {
    LeaderRecord {
        code: code.into(),
        name: name.into(),
        set_code: timtapper_catalog::set_code_of(code).expect("code").into(),
        set_name: set_name.map(Into::into),
        colors: colors.iter().map(|c| (*c).to_owned()).collect(),
    }
}

fn days(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs.iter().map(|(c, d)| ((*c).to_owned(), (*d).to_owned())).collect()
}

#[test]
fn installing_the_bundled_list_over_the_python_database_adds_only_the_leaders_released_since() {
    let (_dir, mut store) = fresh();
    let bundled = Bundled::parse(BUNDLED).expect("parses");
    let added = bundled.leaders.len() - store.leaders().expect("reads").len();
    assert!(added > 0, "ST37 and ST38 at least");
    assert_eq!(
        install_bundled(&mut store, &bundled).expect("installs"),
        Upserted { added, updated: 0 }
    );
    assert_eq!(
        install_bundled(&mut store, &bundled).expect("again"),
        Upserted::default()
    );
    assert_eq!(store.leaders().expect("reads").len(), bundled.leaders.len());
    let stored = store.release_dates().expect("reads");
    assert!(bundled.releases.iter().all(|(code, day)| stored.get(code) == Some(day)));
}

#[test]
fn a_source_without_a_name_keeps_the_stored_one() {
    let (_dir, mut store) = fresh();
    let named = record("OP99-001", "Future Leader", Some("The Future"), &["Purple"]);
    store.upsert_leaders(&[named]).expect("upserts");
    // a source that gives no name sends the code in its place; its other changes are kept
    let nameless = record("OP99-001", "OP99-001", Some("The Future"), &["Yellow"]);
    let upserted = store.upsert_leaders(std::slice::from_ref(&nameless)).expect("upserts");
    assert_eq!(upserted, Upserted { added: 0, updated: 1 });
    let leaders = store.leaders().expect("reads");
    let kept = leaders.iter().find(|l| l.code == "OP99-001").expect("kept");
    assert_eq!(
        (kept.name.as_str(), kept.colors.as_slice()),
        ("Future Leader", &["Yellow".to_owned()][..])
    );
    assert_eq!(store.upsert_leaders(&[nameless]).expect("again"), Upserted::default());
}

#[test]
fn upserting_adds_new_leaders_and_updates_changed_ones_once() {
    let (_dir, mut store) = fresh();
    let new = record("OP99-001", "Future Leader", Some("The Future"), &["Purple", "Yellow"]);
    let renamed = record(LEADERS[0], "Renamed", None, &["Blue"]);
    let upserted = store.upsert_leaders(&[new.clone(), renamed.clone()]).expect("upserts");
    assert_eq!(upserted, Upserted { added: 1, updated: 1 });
    assert_eq!(
        store.upsert_leaders(&[new, renamed]).expect("again"),
        Upserted::default(),
        "idempotent"
    );
    let leaders = store.leaders().expect("reads");
    let future = leaders.iter().find(|l| l.code == "OP99-001").expect("added");
    assert_eq!(
        (future.set_code.as_deref(), future.colors.as_slice()),
        (Some("OP99"), &["Purple".to_owned(), "Yellow".to_owned()][..])
    );
    let changed = leaders.iter().find(|l| l.code == LEADERS[0]).expect("kept");
    assert_eq!(
        (changed.name.as_str(), changed.colors.as_slice()),
        ("Renamed", &["Blue".to_owned()][..])
    );
}

#[test]
fn colours_in_another_order_are_no_change_and_unknown_colours_are_dropped() {
    let (_dir, mut store) = fresh();
    store
        .upsert_leaders(&[record("OP99-002", "Two", None, &["Red", "Green", "Grey"])])
        .expect("adds");
    let again = store
        .upsert_leaders(&[record("OP99-002", "Two", None, &["Green", "Red"])])
        .expect("same");
    assert_eq!(again, Upserted::default());
    let leader = store
        .leaders()
        .expect("reads")
        .into_iter()
        .find(|l| l.code == "OP99-002")
        .expect("there");
    assert_eq!(leader.colors, ["Red", "Green"], "the card's order, as first stored");
}

#[test]
fn release_days_are_added_updated_and_kept() {
    let (_dir, mut store) = fresh();
    let before = store.release_dates().expect("reads");
    let op01 = before.get("OP01").cloned().expect("dated");
    let changed = store
        .set_releases(&days(&[
            ("OP01", &op01),
            ("OP98", "2027-01-01"),
            ("OP02", "2023-03-11"),
        ]))
        .expect("stores");
    assert_eq!(changed, 2, "a new set and a moved day; the same day is no change");
    let after = store.release_dates().expect("reads");
    assert_eq!(after.get("OP98").map(String::as_str), Some("2027-01-01"));
    assert_eq!(after.get("OP02").map(String::as_str), Some("2023-03-11"));
    assert_eq!(after.len(), before.len() + 1, "sets left out keep their days");
}

#[test]
fn leaders_come_most_played_opponents_first_then_by_name() {
    let (_dir, mut store) = fresh();
    sample_event(&mut store);
    let leaders = store.leaders().expect("reads");
    assert_eq!(leaders[0].code, LEADERS[1], "played twice");
    let rest: Vec<&str> = leaders[3..].iter().map(|l| l.name.as_str()).collect();
    let mut sorted = rest.clone();
    sorted.sort_unstable();
    assert_eq!(rest, sorted, "the never-played ones by name");
}

/// The name the catalogue keeps for set `code`.
fn set_name(dir: &tempfile::TempDir, code: &str) -> Option<String> {
    let conn = rusqlite::Connection::open(dir.path().join("timtapper.db")).expect("opens");
    conn.query_row("SELECT name FROM card_set WHERE code = ?1", [code], |row| row.get(0))
        .expect("the set is there")
}

#[test]
fn a_leader_moved_to_another_set_or_recoloured_alone_is_an_update() {
    let (_dir, mut store) = fresh();
    let leader = record("OP99-003", "Three", Some("The Future"), &["Red"]);
    store.upsert_leaders(std::slice::from_ref(&leader)).expect("adds");
    let moved = LeaderRecord {
        set_code: "OP98".into(),
        set_name: Some("The Past".into()),
        ..leader.clone()
    };
    let upserted = store.upsert_leaders(std::slice::from_ref(&moved)).expect("moves");
    assert_eq!(upserted, Upserted { added: 0, updated: 1 }, "only the set changed");
    let recoloured = LeaderRecord {
        colors: vec!["Blue".into()],
        ..moved
    };
    let upserted = store.upsert_leaders(&[recoloured]).expect("recolours");
    assert_eq!(upserted, Upserted { added: 0, updated: 1 }, "only the colours changed");
    let stored = store.leaders().expect("reads");
    let three = stored.iter().find(|l| l.code == "OP99-003").expect("kept");
    assert_eq!(
        (three.set_code.as_deref(), three.colors.as_slice()),
        (Some("OP98"), &["Blue".to_owned()][..])
    );
}

#[test]
fn a_sets_name_is_renamed_when_given_and_kept_when_not() {
    let (dir, mut store) = fresh();
    store
        .upsert_leaders(&[record("OP99-004", "Four", Some("The Future"), &["Red"])])
        .expect("adds");
    store
        .upsert_leaders(&[record("OP99-005", "Five", None, &["Red"])])
        .expect("adds without a set name");
    assert_eq!(set_name(&dir, "OP99").as_deref(), Some("The Future"), "kept");
    store
        .upsert_leaders(&[record("OP99-006", "Six", Some("Future Renamed"), &["Red"])])
        .expect("adds");
    assert_eq!(set_name(&dir, "OP99").as_deref(), Some("Future Renamed"));
}
