/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 23:41:00.000000
+ Revised: 	2026/12/22 23:41:00.000000
*/

//! Taking and putting back whole events (an undo of a link or a merge): an event with its rounds, games, marks and
//! standings is written again under its own id, exactly as it was.

use std::collections::BTreeMap;

use rusqlite::{Connection, params};
use timtapper_events::{Event, EventSnapshot, Refusal, Round, StoreError};

use crate::store::db_error;
use crate::{read, standings, user_edit};

/// The event `id` as it stands, with its standings by round.
pub(crate) fn take(conn: &Connection, id: i64) -> Result<EventSnapshot, StoreError> {
    let event = read::event(conn, id)
        .map_err(|e| db_error(&e))?
        .ok_or(Refusal::EventNotFound(id))?;
    let mut standings_by_round = BTreeMap::new();
    for round_no in event.rounds.iter().map(|round| round.round_no) {
        let rows = standings::read(conn, id, round_no)?;
        if !rows.is_empty() {
            standings_by_round.insert(round_no, rows);
        }
    }
    Ok(EventSnapshot {
        event,
        standings: standings_by_round,
    })
}

/// Deletes every event the snapshots name (their rounds, games and standings go with them), then writes each snapshot
/// back under its id.
pub(crate) fn restore(conn: &Connection, snapshots: &[EventSnapshot]) -> Result<(), StoreError> {
    for snapshot in snapshots {
        conn.execute("DELETE FROM event WHERE id = ?1", [snapshot.event.id])
            .map_err(|e| db_error(&e))?;
    }
    for snapshot in snapshots {
        write_back(conn, snapshot)?;
    }
    tracing::info!(events = snapshots.len(), "events restored from a snapshot");
    Ok(())
}

/// Writes one event back with its own id, rounds, games, marks and standings.
fn write_back(conn: &Connection, snapshot: &EventSnapshot) -> Result<(), StoreError> {
    let event = &snapshot.event;
    write_event_row(conn, event)?;
    for round in &event.rounds {
        write_back_round(conn, event.id, round)?;
    }
    for field in &event.user_set {
        user_edit::mark(conn, "event", event.id, field.key())?;
    }
    for (round_no, rows) in &snapshot.standings {
        standings::replace(conn, event.id, *round_no, rows)?;
    }
    Ok(())
}

/// Writes the event's own row under its id: its fields, its type, leader and set by their ids.
fn write_event_row(conn: &Connection, event: &Event) -> Result<(), StoreError> {
    let type_id: i64 = conn
        .query_row(
            "SELECT id FROM event_type WHERE \"key\" = ?1",
            [event.event_type.key()],
            |r| r.get(0),
        )
        .map_err(|e| db_error(&e))?;
    let leader_id = crate::lookup::optional_leader_id(conn, event.leader.as_ref().map(|l| l.code.as_str()))?;
    let set_id = crate::lookup::optional_set_id(conn, event.set_code.as_deref())?;
    conn.execute(
        "INSERT INTO event (id, name, event_type_id, date, leader_id, notes, placement, players, dropped, finished,
            store, set_id, source, tcg_plus_event_id, refreshed_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
        params![
            event.id,
            event.name,
            type_id,
            event.date,
            leader_id,
            event.notes,
            event.placement,
            event.players,
            event.dropped,
            event.finished,
            event.store,
            set_id,
            event.source.key(),
            event.tcg_plus_event_id,
            event.refreshed_at
        ],
    )
    .map_err(|e| db_error(&e))?;
    Ok(())
}

/// Writes one round of event `event_id` with its games and marks.
fn write_back_round(conn: &Connection, event_id: i64, round: &Round) -> Result<(), StoreError> {
    let opponent_id = crate::lookup::optional_leader_id(conn, round.opponent.as_ref().map(|l| l.code.as_str()))?;
    conn.execute(
        "INSERT INTO \"match\" (event_id, round_no, kind, opponent_leader_id, notes, best_of, source, table_no,
            opponent_name, opponent_member)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            event_id,
            round.round_no,
            round.kind.key(),
            opponent_id,
            round.notes,
            round.best_of,
            round.source.key(),
            round.table_no,
            round.opponent_name,
            round.opponent_member
        ],
    )
    .map_err(|e| db_error(&e))?;
    let match_id = conn.last_insert_rowid();
    for game in &round.games {
        conn.execute(
            "INSERT INTO game (match_id, game_no, result, went_first, chose_turn) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                match_id,
                game.game_no,
                game.result.map(timtapper_events::GameResult::letter),
                game.went_first,
                game.chose_turn
            ],
        )
        .map_err(|e| db_error(&e))?;
    }
    for field in &round.user_set {
        user_edit::mark(conn, "match", match_id, &field.key())?;
    }
    Ok(())
}
