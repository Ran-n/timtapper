/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:27:42.966682
+ Revised: 	2026/12/22 23:52:45.003426
*/

//! The marks a person's change leaves on an event or round that came from Bandai TCG+ (`user_edit`): one row per field
//! the person changed, so a refresh from TCG+ never writes it. A manual row needs no marks (everything in it is the
//! person's), so nothing is written for one.

use std::collections::BTreeSet;

use rusqlite::{Connection, params};
use timtapper_events::{Event, EventField, Round, RoundField, Source, StoreError};

use crate::store::db_error;

/// Marks `fields` of event `now` as the person's: all of them when `now` came from TCG+, only `finished` when typed by hand.
pub(crate) fn mark_event(conn: &Connection, now: &Event, fields: &BTreeSet<EventField>) -> Result<(), StoreError> {
    // a typed event keeps no marks, except its finished state: the day rule must leave a reopened one open
    let manual = now.source == Source::Manual;
    for field in fields.iter().filter(|f| !manual || **f == EventField::Finished) {
        mark(conn, "event", now.id, field.key())?;
    }
    tracing::debug!(
        id = now.id,
        marked = fields.len(),
        "event fields marked as the person's"
    );
    Ok(())
}

/// Marks `fields` of the round stored as match `match_id` (read as `now`) as the person's, when it came from TCG+.
pub(crate) fn mark_round(
    conn: &Connection,
    match_id: i64,
    now: &Round,
    fields: &BTreeSet<RoundField>,
) -> Result<(), StoreError> {
    if now.source == Source::Manual {
        return Ok(());
    }
    for field in fields {
        mark(conn, "match", match_id, &field.key())?;
    }
    tracing::debug!(match_id, marked = fields.len(), "round fields marked as the person's");
    Ok(())
}

/// Records one mark; a mark already there is kept.
pub(crate) fn mark(conn: &Connection, entity: &str, id: i64, field: &str) -> Result<(), StoreError> {
    conn.execute(
        "INSERT INTO user_edit (entity, entity_id, field) VALUES (?1, ?2, ?3) ON CONFLICT DO NOTHING",
        params![entity, id, field],
    )
    .map(|_| ())
    .map_err(|e| db_error(&e))
}
