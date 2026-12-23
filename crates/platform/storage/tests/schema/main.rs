/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:27:46.916566
+ Revised: 	2026/12/23 02:48:30.642686
*/

//! The 0007 schema: the upgrade from the Python app's 0006 keeps every row, and each new rule refuses what it must.
//! Raw SQL is used on purpose: the app's own writes can't reach a refused row, so the database's own rules are what
//! is tested here.

#![cfg(not(target_arch = "wasm32"))]

mod rules;
mod rules_rounds;
mod upgrade;
mod upgrade_0010;

use std::path::{Path, PathBuf};

use rusqlite::{Connection, types::Value};
use timtapper_storage::SqliteStore;

const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/python-0006.db");
const EDITED: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/python-0006-edited.db");

/// A copy of the fixture `from` in `dir`, as `timtapper.db`.
pub(crate) fn copy_of(from: &str, dir: &Path) -> PathBuf {
    let path = dir.join("timtapper.db");
    std::fs::copy(from, &path).expect("copy the fixture");
    path
}

/// A fresh install's database in `dir`, created and upgraded the way the app does it.
pub(crate) fn fresh_file(dir: &Path) -> PathBuf {
    let path = dir.join("timtapper.db");
    drop(SqliteStore::open_or_create(&path).expect("created"));
    path
}

/// A connection to the file, with foreign keys on as the app runs it.
pub(crate) fn raw(path: &Path) -> Connection {
    let conn = Connection::open(path).expect("open");
    conn.pragma_update(None, "foreign_keys", true).expect("foreign keys");
    conn
}

/// The error text the database gives for `sql`; a statement it accepts fails the test.
pub(crate) fn refused(conn: &Connection, sql: &str) -> String {
    match conn.execute_batch(sql) {
        Err(error) => error.to_string(),
        Ok(()) => panic!("the database accepted a row it must refuse: {sql}"),
    }
}

/// Every value of every row of `table` (the first `columns` of them, all when `None`), in rowid order.
pub(crate) fn dump(conn: &Connection, table: &str, columns: Option<usize>) -> Vec<Vec<String>> {
    let mut stmt = conn
        .prepare(&format!("SELECT * FROM \"{table}\" ORDER BY rowid"))
        .expect("prepare");
    let count = columns.unwrap_or_else(|| stmt.column_count());
    let rows = stmt
        .query_map([], |row| {
            (0..count)
                .map(|i| row.get::<_, Value>(i).map(|v| format!("{v:?}")))
                .collect::<Result<Vec<String>, _>>()
        })
        .expect("query");
    rows.collect::<Result<_, _>>().expect("rows")
}

/// The number of rows in `table`.
pub(crate) fn count(conn: &Connection, table: &str) -> i64 {
    conn.query_row(&format!("SELECT count(*) FROM \"{table}\""), [], |r| r.get(0))
        .expect("count")
}
