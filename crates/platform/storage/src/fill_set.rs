/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 17:07:04.577975
+ Revised: 	2026/12/22 17:17:31.452106
*/

//! Filling the set of an imported event that has none: the backfill's write. It is the system's, not the person's, so no
//! mark is left, and it never overwrites a set the person set or cleared (the `set` mark of `user_edit`).

use rusqlite::{Connection, OptionalExtension, params};
use timtapper_events::{EventField, StoreError};

use crate::store::db_error;

/// The fill: the set goes in only where the event has none, is from TCG+, and its set carries no mark.
const FILL: &str = "UPDATE event SET set_id = ?2 WHERE id = ?1 AND set_id IS NULL AND tcg_plus_event_id IS NOT NULL \
    AND NOT EXISTS (SELECT 1 FROM user_edit WHERE entity = 'event' AND entity_id = ?1 AND field = ?3)";

/// Fills event `id` with the set `code` when that is allowed (see [`FILL`]); whether it was filled.
///
/// # Errors
/// [`StoreError::Database`] when the lookup or the write fails.
pub(crate) fn fill(conn: &Connection, id: i64, code: &str) -> Result<bool, StoreError> {
    let set_id: Option<i64> = conn
        .query_row("SELECT id FROM card_set WHERE code = ?1", [code], |row| row.get(0))
        .optional()
        .map_err(|e| db_error(&e))?;
    let Some(set_id) = set_id else {
        return Ok(false);
    };
    let filled = conn
        .execute(FILL, params![id, set_id, EventField::SetCode.key()])
        .map_err(|e| db_error(&e))?;
    Ok(filled > 0)
}
