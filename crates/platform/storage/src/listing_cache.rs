/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 23:31:27.630788
+ Revised: 	2026/12/23 00:14:26.241434
*/

//! The kept TCG+ list (item 35, `migrate_0009.sql`): the player's events as TCG+ last listed them, per tab, so the
//! screen can show them at once. A tab is read and written whole; nothing here is the person's data, and no backup
//! carries it.

use rusqlite::{Connection, OptionalExtension, params};
use timtapper_events::StoreError;

use crate::store::db_error;

/// One event of the kept list, as TCG+ listed it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptEvent {
    /// TCG+'s id of the event.
    pub tcg_id: i64,
    /// The series title, when TCG+ gave one.
    pub series_title: Option<String>,
    /// The store or organiser, when TCG+ gave one.
    pub organiser: Option<String>,
    /// When it starts, as TCG+ writes it.
    pub start: Option<String>,
}

/// One tab of the kept list: its events in order, TCG+'s total and when the tab was last read.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct KeptTab {
    /// The events, first on screen first.
    pub events: Vec<KeptEvent>,
    /// The total TCG+ reported for the tab (`None` when it didn't say).
    pub total: Option<u32>,
    /// When the tab was last read (`YYYY-MM-DD HH:MM`, local), `None` when it never was.
    pub refreshed_at: Option<String>,
}

/// The tab numbers (TCG+'s `selected_tab`) the list keeps.
const TABS: [u8; 2] = [1, 3];

/// The kept tab `tab` (empty when nothing is kept for it).
///
/// # Errors
/// [`StoreError::Database`] when the read fails.
pub(crate) fn read_tab(conn: &Connection, tab: u8) -> Result<KeptTab, StoreError> {
    let mut stmt = conn
        .prepare("SELECT tcg_id, series_title, organiser, start FROM tcg_plus_listing WHERE tab = ?1 ORDER BY position")
        .map_err(|e| db_error(&e))?;
    let events = stmt
        .query_map([tab], |row| {
            Ok(KeptEvent {
                tcg_id: row.get(0)?,
                series_title: row.get(1)?,
                organiser: row.get(2)?,
                start: row.get(3)?,
            })
        })
        .map_err(|e| db_error(&e))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| db_error(&e))?;
    let facts: Option<(Option<u32>, String)> = conn
        .query_row(
            "SELECT total, refreshed_at FROM tcg_plus_listing_tab WHERE tab = ?1",
            [tab],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
        .map_err(|e| db_error(&e))?;
    let (total, refreshed_at) = facts.map_or((None, None), |(total, at)| (total, Some(at)));
    Ok(KeptTab {
        events,
        total,
        refreshed_at,
    })
}

/// Replaces tab `tab` whole with the tab's events, total and read time (one transaction).
///
/// # Errors
/// [`StoreError::Database`] when the tab has no read time, or a write fails (an event listed twice is refused); nothing
/// is changed then.
pub(crate) fn replace_tab(conn: &mut Connection, tab: u8, kept: &KeptTab) -> Result<(), StoreError> {
    if !TABS.contains(&tab) {
        return Err(StoreError::Database(format!("TCG+ tab {tab} is not kept")));
    }
    let at = kept
        .refreshed_at
        .as_deref()
        .ok_or_else(|| StoreError::Database("a kept TCG+ tab is written with the time it was read".into()))?;
    let tx = conn.transaction().map_err(|e| db_error(&e))?;
    tx.execute("DELETE FROM tcg_plus_listing WHERE tab = ?1", [tab])
        .map_err(|e| db_error(&e))?;
    for (position, event) in kept.events.iter().enumerate() {
        tx.execute(
            "INSERT INTO tcg_plus_listing (tab, tcg_id, position, series_title, organiser, start) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                tab,
                event.tcg_id,
                i64::try_from(position).unwrap_or(i64::MAX),
                event.series_title,
                event.organiser,
                event.start
            ],
        )
        .map_err(|e| db_error(&e))?;
    }
    tx.execute(
        "INSERT OR REPLACE INTO tcg_plus_listing_tab (tab, total, refreshed_at) VALUES (?1, ?2, ?3)",
        params![tab, kept.total, at],
    )
    .map_err(|e| db_error(&e))?;
    tx.commit().map_err(|e| db_error(&e))
}

/// Forgets the whole kept list (sign-out).
///
/// # Errors
/// [`StoreError::Database`] when the delete fails.
pub(crate) fn clear(conn: &mut Connection) -> Result<(), StoreError> {
    let tx = conn.transaction().map_err(|e| db_error(&e))?;
    tx.execute_batch("DELETE FROM tcg_plus_listing; DELETE FROM tcg_plus_listing_tab;")
        .map_err(|e| db_error(&e))?;
    tx.commit().map_err(|e| db_error(&e))
}
