/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:39:26.543277
+ Revised: 	2026/12/25 00:04:27.944443
*/

//! Adding, changing and deleting events, as `EventRepository.create`, `update` and `delete` do in the Python app.

use rusqlite::{Connection, ToSql, params};
use timtapper_events::{
    Event, EventChange, NewEvent, StoreError, check_place_in_field, check_placement, check_players, checked_date,
    checked_name, checked_store,
};

use crate::lookup::{event_type_id, existing_event, optional_leader_id, optional_set_id};
use crate::store::db_error;

/// Adds `new`; returns its id.
pub(crate) fn create(conn: &Connection, new: &NewEvent) -> Result<i64, StoreError> {
    let name = checked_name(&new.name)?;
    let date = checked_date(&new.date)?;
    let leader_id = optional_leader_id(conn, new.leader.as_deref())?;
    let type_id = event_type_id(conn, new.event_type).map_err(|e| db_error(&e))?;
    conn.execute(
        "INSERT INTO event (name, event_type_id, date, leader_id) VALUES (?1, ?2, ?3, ?4)",
        params![name, type_id, date, leader_id],
    )
    .map_err(|e| db_error(&e))?;
    let id = conn.last_insert_rowid();
    tracing::info!(id, event_type = new.event_type.key(), date, "event created");
    Ok(id)
}

/// One column's new value.
type Set = (&'static str, Box<dyn ToSql>);

/// Applies `change` to event `now` (as it stands before the change) and marks the fields it really changes as the
/// person's, when the event came from TCG+.
pub(crate) fn update(conn: &Connection, now: &Event, change: &EventChange) -> Result<(), StoreError> {
    apply(conn, now, change)?;
    crate::user_edit::mark_event(conn, now, &change.touched(now))
}

/// Writes `change` to event `now` without marking anything: the screens' changes go through [`update`], a TCG+ refresh
/// writes what the person hasn't marked through here.
pub(crate) fn apply(conn: &Connection, now: &Event, change: &EventChange) -> Result<(), StoreError> {
    let mut sets = own_fields(change)?;
    sets.extend(linked_fields(conn, change)?);
    check_placement(change.placement.flatten())?;
    check_players(change.players.flatten())?;
    check_place_in_field(
        change.placement.unwrap_or(now.placement),
        change.players.unwrap_or(now.players),
    )?;
    for (column, value) in &sets {
        conn.execute(
            &format!("UPDATE event SET {column} = ?1 WHERE id = ?2"),
            params![value, now.id],
        )
        .map_err(|e| db_error(&e))?;
    }
    let columns: Vec<&str> = sets.iter().map(|(c, _)| *c).collect();
    tracing::info!(id = now.id, ?columns, "event updated");
    Ok(())
}

/// The columns `change` sets that need no lookup.
fn own_fields(change: &EventChange) -> Result<Vec<Set>, StoreError> {
    let mut sets: Vec<Set> = Vec::new();
    if let Some(name) = &change.name {
        sets.push(("name", Box::new(checked_name(name)?)));
    }
    if let Some(date) = &change.date {
        sets.push(("date", Box::new(checked_date(date)?)));
    }
    if let Some(notes) = &change.notes {
        sets.push(("notes", Box::new(notes.clone())));
    }
    if let Some(placement) = change.placement {
        sets.push(("placement", Box::new(placement)));
    }
    if let Some(players) = change.players {
        sets.push(("players", Box::new(players)));
    }
    if let Some(dropped) = change.dropped {
        sets.push(("dropped", Box::new(dropped)));
    }
    if let Some(finished) = change.finished {
        sets.push(("finished", Box::new(finished)));
    }
    if let Some(store) = &change.store {
        sets.push(("store", Box::new(checked_store(store)?)));
    }
    Ok(sets)
}

/// The columns `change` sets that point at another table.
fn linked_fields(conn: &Connection, change: &EventChange) -> Result<Vec<Set>, StoreError> {
    let mut sets: Vec<Set> = Vec::new();
    if let Some(event_type) = change.event_type {
        sets.push((
            "event_type_id",
            Box::new(event_type_id(conn, event_type).map_err(|e| db_error(&e))?),
        ));
    }
    if let Some(leader) = &change.leader {
        sets.push(("leader_id", Box::new(optional_leader_id(conn, leader.as_deref())?)));
    }
    if let Some(set_code) = &change.set_code {
        sets.push(("set_id", Box::new(optional_set_id(conn, set_code.as_deref())?)));
    }
    Ok(sets)
}

/// Deletes event `id`; its rounds and games go with it (the schema cascades).
pub(crate) fn delete(conn: &Connection, id: i64) -> Result<(), StoreError> {
    existing_event(conn, id)?;
    conn.execute("DELETE FROM event WHERE id = ?1", [id])
        .map_err(|e| db_error(&e))?;
    tracing::info!(id, "event deleted");
    Ok(())
}
