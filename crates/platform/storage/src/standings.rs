/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:27:42.621662
+ Revised: 	2026/12/25 00:04:27.907781
*/

//! A round's standings table as Bandai TCG+ showed it: replaced whole for a round, read back in TCG+'s order.

use std::collections::BTreeMap;

use rusqlite::{Connection, params};
use timtapper_events::{Refusal, StandingRow, StoreError};

use crate::lookup::existing_event;
use crate::store::db_error;

/// Replaces the standings saved for round `round_no` of event `event_id` with `rows`.
pub(crate) fn replace(conn: &Connection, event_id: i64, round_no: u32, rows: &[StandingRow]) -> Result<(), StoreError> {
    existing_event(conn, event_id)?;
    if round_no == 0 {
        return Err(Refusal::RoundNotFound { event_id, round_no }.into());
    }
    clear(conn, event_id, round_no)?;
    for row in rows {
        insert(conn, event_id, round_no, row).map_err(|e| db_error(&e))?;
    }
    tracing::info!(event_id, round_no, rows = rows.len(), "standings saved");
    Ok(())
}

/// Moves the standings saved for round `from` to round `to`, in place of any saved there.
pub(crate) fn renumber(conn: &Connection, event_id: i64, (from, to): (u32, u32)) -> Result<(), StoreError> {
    clear(conn, event_id, to)?;
    conn.execute(
        "UPDATE standing SET round_no = ?1 WHERE event_id = ?2 AND round_no = ?3",
        params![to, event_id, from],
    )
    .map(|_| ())
    .map_err(|e| db_error(&e))
}

/// The highest round with saved standings, if any.
pub(crate) fn last_round(conn: &Connection, event_id: i64) -> Result<Option<u32>, StoreError> {
    conn.query_row(
        "SELECT MAX(round_no) FROM standing WHERE event_id = ?1",
        [event_id],
        |r| r.get(0),
    )
    .map_err(|e| db_error(&e))
}

/// Removes the standings saved for a round, if any.
pub(crate) fn clear(conn: &Connection, event_id: i64, round_no: u32) -> Result<(), StoreError> {
    conn.execute(
        "DELETE FROM standing WHERE event_id = ?1 AND round_no = ?2",
        params![event_id, round_no],
    )
    .map(|_| ())
    .map_err(|e| db_error(&e))
}

pub(crate) fn insert(conn: &Connection, event_id: i64, round_no: u32, row: &StandingRow) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO standing (event_id, round_no, position, rank, player_name, member, wins, losses, draws, points,
            omw, ogw, oomw, is_self)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
        params![
            event_id,
            round_no,
            row.position,
            row.rank,
            row.player_name,
            row.member,
            row.wins,
            row.losses,
            row.draws,
            row.points,
            row.omw,
            row.ogw,
            row.oomw,
            row.is_self
        ],
    )
    .map(|_| ())
}

/// The standings saved for round `round_no` of event `event_id`, in the order TCG+ listed them.
pub(crate) fn read(conn: &Connection, event_id: i64, round_no: u32) -> Result<Vec<StandingRow>, StoreError> {
    let mut stmt = conn
        .prepare(
            "SELECT position, rank, player_name, member, wins, losses, draws, points, omw, ogw, oomw, is_self
             FROM standing WHERE event_id = ?1 AND round_no = ?2 ORDER BY position",
        )
        .map_err(|e| db_error(&e))?;
    let rows = stmt
        .query_map(params![event_id, round_no], |r| {
            Ok(StandingRow {
                position: r.get(0)?,
                rank: r.get(1)?,
                player_name: r.get(2)?,
                member: r.get(3)?,
                wins: r.get(4)?,
                losses: r.get(5)?,
                draws: r.get(6)?,
                points: r.get(7)?,
                omw: r.get(8)?,
                ogw: r.get(9)?,
                oomw: r.get(10)?,
                is_self: r.get(11)?,
            })
        })
        .map_err(|e| db_error(&e))?;
    rows.collect::<Result<_, _>>().map_err(|e| db_error(&e))
}

/// Every saved standings row of every event, as `(round number, row)` lists by event id, for a backup.
pub(crate) fn read_all(conn: &Connection) -> Result<BTreeMap<i64, Vec<(u32, StandingRow)>>, StoreError> {
    let mut stmt = conn
        .prepare(
            "SELECT event_id, round_no, position, rank, player_name, member, wins, losses, draws, points, omw, ogw,
                oomw, is_self
             FROM standing ORDER BY event_id, round_no, position",
        )
        .map_err(|e| db_error(&e))?;
    let rows = stmt
        .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, u32>(1)?, row(r)?)))
        .map_err(|e| db_error(&e))?;
    let mut out: BTreeMap<i64, Vec<(u32, StandingRow)>> = BTreeMap::new();
    for item in rows {
        let (event_id, round_no, row) = item.map_err(|e| db_error(&e))?;
        out.entry(event_id).or_default().push((round_no, row));
    }
    Ok(out)
}

/// One standings row from a `standing` query whose columns start at position (`position` first, `is_self` last).
fn row(r: &rusqlite::Row) -> rusqlite::Result<StandingRow> {
    Ok(StandingRow {
        position: r.get(2)?,
        rank: r.get(3)?,
        player_name: r.get(4)?,
        member: r.get(5)?,
        wins: r.get(6)?,
        losses: r.get(7)?,
        draws: r.get(8)?,
        points: r.get(9)?,
        omw: r.get(10)?,
        ogw: r.get(11)?,
        oomw: r.get(12)?,
        is_self: r.get(13)?,
    })
}
