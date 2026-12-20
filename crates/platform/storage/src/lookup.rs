/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:39:26.172185
+ Revised: 	2026/12/20 12:27:07.825188
*/

//! Finding the rows a change refers to: leaders and sets by code, event types by key, rounds by event and number.
//! A missing one is a [`Refusal`], never a silent `NULL`.

use rusqlite::{Connection, OptionalExtension, params};
use timtapper_events::{EventType, Refusal, RoundAt, StoreError};

use crate::store::db_error;

fn one(conn: &Connection, sql: &str, key: impl rusqlite::ToSql) -> Result<Option<i64>, StoreError> {
    conn.query_row(sql, [key], |r| r.get(0))
        .optional()
        .map_err(|e| db_error(&e))
}

/// The id of the leader with card code `code`.
pub(crate) fn leader_id(conn: &Connection, code: &str) -> Result<i64, StoreError> {
    one(conn, "SELECT id FROM leader WHERE code = ?1", code)?.ok_or_else(|| Refusal::UnknownLeader(code.into()).into())
}

/// The id of the leader `code` names, `None` for none.
pub(crate) fn optional_leader_id(conn: &Connection, code: Option<&str>) -> Result<Option<i64>, StoreError> {
    code.map(|c| leader_id(conn, c)).transpose()
}

/// The id of the set with code `code`, `None` for none.
pub(crate) fn optional_set_id(conn: &Connection, code: Option<&str>) -> Result<Option<i64>, StoreError> {
    code.map(|c| {
        one(conn, "SELECT id FROM card_set WHERE code = ?1", c)?.ok_or_else(|| Refusal::UnknownSet(c.into()).into())
    })
    .transpose()
}

/// The id of an event type. The schema seeds the Python app's types; a later one is added the first time an event
/// uses it, so a database that never does stays readable by every older version.
pub(crate) fn event_type_id(conn: &Connection, event_type: EventType) -> rusqlite::Result<i64> {
    conn.execute(
        "INSERT INTO event_type (\"key\") VALUES (?1) ON CONFLICT (\"key\") DO NOTHING",
        [event_type.key()],
    )?;
    conn.query_row(
        "SELECT id FROM event_type WHERE \"key\" = ?1",
        [event_type.key()],
        |r| r.get(0),
    )
}

/// That event `id` exists.
pub(crate) fn existing_event(conn: &Connection, id: i64) -> Result<(), StoreError> {
    one(conn, "SELECT id FROM event WHERE id = ?1", id)?
        .map(|_| ())
        .ok_or_else(|| Refusal::EventNotFound(id).into())
}

/// The id of the round at `at`.
pub(crate) fn round_id(conn: &Connection, at: RoundAt) -> Result<i64, StoreError> {
    conn.query_row(
        "SELECT id FROM \"match\" WHERE event_id = ?1 AND round_no = ?2",
        params![at.event_id, at.round_no],
        |r| r.get(0),
    )
    .optional()
    .map_err(|e| db_error(&e))?
    .ok_or_else(|| {
        Refusal::RoundNotFound {
            event_id: at.event_id,
            round_no: at.round_no,
        }
        .into()
    })
}
