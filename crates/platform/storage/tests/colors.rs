/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:39:26.723710
+ Revised: 	2026/12/02 21:15:26.235294
*/

//! Every card colour the database knows has a hue to draw it in (`test_every_card_color_has_a_hue`).

use std::collections::BTreeSet;

use timtapper_catalog::CARD_COLORS;
use timtapper_storage::SqliteStore;

#[test]
fn every_card_colour_in_a_fresh_database_has_a_hue() {
    let mut store = SqliteStore::create_in_memory().expect("a fresh database");
    let bytes = store.to_bytes().expect("serializes");
    let mut conn = rusqlite::Connection::open_in_memory().expect("sqlite");
    conn.deserialize_read_exact(rusqlite::MAIN_DB, bytes.as_slice(), bytes.len(), true)
        .expect("loads");
    let mut stmt = conn.prepare("SELECT name FROM color").expect("query");
    let stored: BTreeSet<String> = stmt
        .query_map([], |row| row.get(0))
        .expect("rows")
        .collect::<Result<_, _>>()
        .expect("names");
    let hues: BTreeSet<String> = CARD_COLORS.iter().map(|(name, _)| (*name).to_owned()).collect();
    assert_eq!(stored, hues);
}
