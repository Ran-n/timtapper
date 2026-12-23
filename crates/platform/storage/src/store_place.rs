/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 04:05:00.000000
+ Revised: 	2026/12/23 04:05:00.000000
*/

//! The place of each store (item 55, `migrate_0011.sql`): written by every import or refresh that gives one, read by
//! the Upcoming search for the stores the person has played at. The store's name is the text the import stores in
//! `event.store`, so the two join exactly.

use rusqlite::{Connection, params};
use timtapper_events::{Place, StoreError};

use crate::store::db_error;

/// A store with its place, as TCG+ gave it.
#[derive(Debug, Clone, PartialEq)]
pub struct StorePlace {
    /// The store's name, as the import stores it.
    pub store: String,
    /// Where it is.
    pub place: Place,
    /// When the place was last given (`YYYY-MM-DD HH:MM:SS`, UTC).
    pub last_seen: String,
}

/// A store the person has played at (an imported event of theirs), with its place and how many of their events it
/// holds. Most played first; ties by name.
#[derive(Debug, Clone, PartialEq)]
pub struct StoreCentre {
    /// The store's name.
    pub store: String,
    /// Where it is.
    pub place: Place,
    /// How many of the person's imported events were held there.
    pub played: u32,
}

/// Records `place` for `store`, replacing the place kept for it. An empty name is nothing to key by, and is skipped.
///
/// # Errors
/// [`StoreError::Database`] when the write fails.
pub(crate) fn upsert(conn: &Connection, store: &str, place: Place, seen: &str) -> Result<(), StoreError> {
    if store.is_empty() {
        return Ok(());
    }
    conn.execute(
        "INSERT INTO store_place (store, lat, lng, last_seen) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(store) DO UPDATE SET lat = excluded.lat, lng = excluded.lng, last_seen = excluded.last_seen",
        params![store, place.lat, place.lng, seen],
    )
    .map_err(|e| db_error(&e))?;
    Ok(())
}

/// Every stored place, by store name.
///
/// # Errors
/// [`StoreError::Database`] when the read fails.
pub fn read_all(conn: &Connection) -> Result<Vec<StorePlace>, StoreError> {
    let mut stmt = conn
        .prepare("SELECT store, lat, lng, last_seen FROM store_place ORDER BY store")
        .map_err(|e| db_error(&e))?;
    let rows = stmt
        .query_map([], |row| {
            Ok(StorePlace {
                store: row.get(0)?,
                place: Place {
                    lat: row.get(1)?,
                    lng: row.get(2)?,
                },
                last_seen: row.get(3)?,
            })
        })
        .map_err(|e| db_error(&e))?;
    rows.collect::<Result<_, _>>().map_err(|e| db_error(&e))
}

/// The stores the person has played at that have a place, most played first.
///
/// # Errors
/// [`StoreError::Database`] when the read fails.
pub fn centres(conn: &Connection) -> Result<Vec<StoreCentre>, StoreError> {
    let mut stmt = conn
        .prepare(
            "SELECT p.store, p.lat, p.lng, count(*) AS played
             FROM event e JOIN store_place p ON p.store = e.store
             WHERE e.tcg_plus_event_id IS NOT NULL
             GROUP BY p.store, p.lat, p.lng
             ORDER BY played DESC, p.store",
        )
        .map_err(|e| db_error(&e))?;
    let rows = stmt
        .query_map([], |row| {
            Ok(StoreCentre {
                store: row.get(0)?,
                place: Place {
                    lat: row.get(1)?,
                    lng: row.get(2)?,
                },
                played: row.get(3)?,
            })
        })
        .map_err(|e| db_error(&e))?;
    rows.collect::<Result<_, _>>().map_err(|e| db_error(&e))
}
