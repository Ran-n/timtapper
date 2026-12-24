/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:27:44.362478
+ Revised: 	2026/12/25 00:04:27.974165
*/

//! Storing events gathered from Bandai TCG+: a new one with its rounds, or a refresh merged into the one already stored,
//! writing only the fields and rounds the person hasn't changed (`user_set`). A merge makes no marks.

use rusqlite::{Connection, OptionalExtension, params};
use timtapper_events::{
    EventChange, ImportedEvent, ROUNDS_MAX, Refusal, Source, StoreError, check_place_in_field, check_placement,
    check_players, checked_date, checked_name,
};

use crate::lookup::{event_type_id, optional_leader_id, optional_set_id};
use crate::store::db_error;
use crate::{read, realign, store_place, write_event, write_imported_rounds};

/// Stores `new` as a new event with its rounds; returns its id.
pub(crate) fn create(conn: &Connection, new: &ImportedEvent) -> Result<i64, StoreError> {
    check_rounds(new)?;
    if stored_id(conn, new.tcg_plus_event_id)?.is_some() {
        return Err(Refusal::AlreadyImported(new.tcg_plus_event_id).into());
    }
    let id = insert_event(conn, new)?;
    record_place(conn, new)?;
    for round in &new.rounds {
        write_imported_rounds::insert(conn, id, round)?;
    }
    tracing::info!(id, rounds = new.rounds.len(), "event imported from tcg plus");
    Ok(id)
}

/// Merges the refresh `incoming` into event `id`, which must have come from TCG+ (the caller finds it by its TCG+ id).
pub(crate) fn merge(conn: &Connection, id: i64, incoming: &ImportedEvent) -> Result<(), StoreError> {
    let mut now = read::event(conn, id)
        .map_err(|e| db_error(&e))?
        .ok_or(Refusal::EventNotFound(id))?;
    if now.source == Source::Manual {
        return Err(Refusal::NotFromTcgPlus(id).into());
    }
    check_rounds(incoming)?;
    if realign::realign(conn, &now, &incoming.rounds)? {
        now = read::event(conn, id)
            .map_err(|e| db_error(&e))?
            .ok_or(Refusal::EventNotFound(id))?;
    }
    write_event::apply(conn, &now, &EventChange::from_import(incoming, &now.user_set))?;
    for round in &incoming.rounds {
        match now.rounds.iter().find(|r| r.round_no == round.round_no) {
            // a round the person added by hand is theirs whole: a refresh never writes over it
            Some(stored) if stored.source == Source::Manual => {}
            Some(stored) => write_imported_rounds::merge(conn, id, round, stored)?,
            None => write_imported_rounds::insert(conn, id, round)?,
        }
    }
    conn.execute(
        "UPDATE event SET refreshed_at = ?1 WHERE id = ?2",
        params![incoming.refreshed_at, id],
    )
    .map_err(|e| db_error(&e))?;
    record_place(conn, incoming)?;
    tracing::info!(id, rounds = incoming.rounds.len(), "event refreshed from tcg plus");
    Ok(())
}

/// Keeps the place TCG+ gave the event's store, when it gave one (`store_place`, for the Upcoming search).
fn record_place(conn: &Connection, new: &ImportedEvent) -> Result<(), StoreError> {
    match new.place {
        Some(place) => store_place::upsert(conn, &new.store, place, &new.refreshed_at),
        None => Ok(()),
    }
}

/// The id of the event stored under this TCG+ id, if any.
pub(crate) fn stored_id(conn: &Connection, tcg_plus_event_id: i64) -> Result<Option<i64>, StoreError> {
    conn.query_row(
        "SELECT id FROM event WHERE tcg_plus_event_id = ?1",
        [tcg_plus_event_id],
        |r| r.get(0),
    )
    .optional()
    .map_err(|e| db_error(&e))
}

pub(crate) fn check_rounds(new: &ImportedEvent) -> Result<(), StoreError> {
    if new.rounds.len() > ROUNDS_MAX {
        return Err(Refusal::TooManyRounds.into());
    }
    Ok(())
}

fn insert_event(conn: &Connection, new: &ImportedEvent) -> Result<i64, StoreError> {
    let name = checked_name(&new.name)?;
    let date = checked_date(&new.date)?;
    check_placement(new.placement)?;
    check_players(new.players)?;
    check_place_in_field(new.placement, new.players)?;
    let leader_id = optional_leader_id(conn, new.leader.as_deref())?;
    let set_id = optional_set_id(conn, new.set_code.as_deref())?;
    let type_id = event_type_id(conn, new.event_type).map_err(|e| db_error(&e))?;
    conn.execute(
        "INSERT INTO event (name, event_type_id, date, leader_id, notes, placement, players, dropped, finished, store,
            set_id, source, tcg_plus_event_id, refreshed_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
        params![
            name,
            type_id,
            date,
            leader_id,
            new.notes,
            new.placement,
            new.players,
            new.dropped,
            new.finished,
            new.store,
            set_id,
            Source::TcgPlus.key(),
            new.tcg_plus_event_id,
            new.refreshed_at
        ],
    )
    .map_err(|e| db_error(&e))?;
    Ok(conn.last_insert_rowid())
}
