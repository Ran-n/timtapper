/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 23:32:26.635065
+ Revised: 	2026/12/22 23:32:26.635065
*/

//! Linking a hand-made event to the TCG+ event it is (item 48) and merging a TCG+ copy into a hand-made event (item 49).
//! The person's filled fields and round parts stay theirs: they are marked (`user_edit`) before TCG+'s values are written,
//! so a later refresh leaves them alone too. Everything runs inside the caller's transaction.

use std::collections::BTreeSet;

use rusqlite::{Connection, params};
use timtapper_events::{
    Event, EventChange, EventField, ImportedEvent, ImportedRound, Refusal, Round, RoundAt, RoundField, Source,
    StoreError,
};

use crate::store::db_error;
use crate::{read, standings, user_edit, write_event, write_imported, write_imported_rounds};

/// The event fields the person filled on a hand-made event: they stay theirs when it is linked.
fn filled_fields(now: &Event) -> BTreeSet<EventField> {
    let mut fields = BTreeSet::from([EventField::Name, EventField::EventType, EventField::Date]);
    let presence = [
        (now.leader.is_some(), EventField::Leader),
        (!now.notes.is_empty(), EventField::Notes),
        (!now.store.is_empty(), EventField::Store),
        (now.placement.is_some(), EventField::Placement),
        (now.players.is_some(), EventField::Players),
        (now.dropped, EventField::Dropped),
        (now.finished, EventField::Finished),
        (now.set_code.is_some(), EventField::SetCode),
    ];
    fields.extend(presence.into_iter().filter(|(set, _)| *set).map(|(_, field)| field));
    fields
}

/// The round parts the person filled on a hand-made round: its opponent, its notes, the results they gave where TCG+
/// gives none, and the turn order and die roll they entered. TCG+'s results win where both have one.
fn filled_round_fields(stored: &Round, incoming: &ImportedRound) -> BTreeSet<RoundField> {
    let mut fields = BTreeSet::new();
    if stored.opponent.is_some() {
        fields.insert(RoundField::Opponent);
    }
    if !stored.notes.is_empty() {
        fields.insert(RoundField::Notes);
    }
    for game_no in 1..=3 {
        let game = stored.game(game_no);
        let gathered = incoming
            .games
            .iter()
            .find(|g| g.game_no == game_no)
            .and_then(|g| g.result);
        if game.result.is_some() && gathered.is_none() {
            fields.insert(RoundField::Results(game_no));
        }
        if game.went_first.is_some() || game.chose_turn.is_some() {
            fields.insert(RoundField::TurnOrder(game_no));
        }
    }
    fields
}

/// Writes the person's marks for event `id`, one `user_edit` row per field.
fn mark_event(conn: &Connection, id: i64, fields: &BTreeSet<EventField>) -> Result<(), StoreError> {
    for field in fields {
        user_edit::mark(conn, "event", id, field.key())?;
    }
    Ok(())
}

/// Links TCG+ event `incoming` into the hand-made event `id`. `also` are event fields the person changed on a copy
/// being merged in: they stay theirs too.
pub(crate) fn link(
    conn: &Connection,
    id: i64,
    incoming: &ImportedEvent,
    also: &BTreeSet<EventField>,
) -> Result<(), StoreError> {
    let now = read::event(conn, id)
        .map_err(|e| db_error(&e))?
        .ok_or(Refusal::EventNotFound(id))?;
    if now.source != Source::Manual {
        return Err(Refusal::AlreadyImported(incoming.tcg_plus_event_id).into());
    }
    if write_imported::stored_id(conn, incoming.tcg_plus_event_id)?.is_some() {
        return Err(Refusal::AlreadyImported(incoming.tcg_plus_event_id).into());
    }
    write_imported::check_rounds(incoming)?;
    let mut kept = filled_fields(&now);
    kept.extend(also.iter().copied());
    mark_event(conn, id, &kept)?;
    write_event::apply(conn, &now, &EventChange::from_import(incoming, &kept))?;
    conn.execute(
        "UPDATE event SET source = ?1, tcg_plus_event_id = ?2, refreshed_at = ?3 WHERE id = ?4",
        params![
            Source::TcgPlus.key(),
            incoming.tcg_plus_event_id,
            incoming.refreshed_at,
            id
        ],
    )
    .map_err(|e| db_error(&e))?;
    for round in &incoming.rounds {
        link_round(
            conn,
            id,
            round,
            now.rounds.iter().find(|r| r.round_no == round.round_no),
        )?;
    }
    tracing::info!(id, rounds = incoming.rounds.len(), "hand-made event linked to tcg plus");
    Ok(())
}

/// Links one TCG+ round into event `event_id`: a round the event lacks is added; a hand-made one is marked where the
/// person filled it, then takes TCG+'s values as a TCG+ round.
fn link_round(
    conn: &Connection,
    event_id: i64,
    incoming: &ImportedRound,
    stored: Option<&Round>,
) -> Result<(), StoreError> {
    let Some(stored) = stored else {
        return write_imported_rounds::insert(conn, event_id, incoming);
    };
    let match_id = crate::lookup::round_id(
        conn,
        RoundAt {
            event_id,
            round_no: stored.round_no,
        },
    )?;
    let kept = filled_round_fields(stored, incoming);
    for field in &kept {
        user_edit::mark(conn, "match", match_id, &field.key())?;
    }
    conn.execute(
        "UPDATE \"match\" SET source = ?1 WHERE id = ?2",
        params![Source::TcgPlus.key(), match_id],
    )
    .map_err(|e| db_error(&e))?;
    let marked = Round {
        user_set: kept,
        ..stored.clone()
    };
    write_imported_rounds::merge(conn, event_id, incoming, &marked)
}

/// Merges the TCG+ copy `imported_id` into the hand-made event `manual_id`: the copy's standings move over where the
/// hand-made event has none for a round, the copy is deleted (which frees its TCG+ id), and its values are linked in.
pub(crate) fn merge_into_manual(conn: &Connection, imported_id: i64, manual_id: i64) -> Result<(), StoreError> {
    let copy = read::event(conn, imported_id)
        .map_err(|e| db_error(&e))?
        .ok_or(Refusal::EventNotFound(imported_id))?;
    let incoming = copy.to_imported().ok_or(Refusal::NotFromTcgPlus(imported_id))?;
    for round in &copy.rounds {
        let rows = standings::read(conn, imported_id, round.round_no)?;
        if !rows.is_empty() && standings::read(conn, manual_id, round.round_no)?.is_empty() {
            standings::replace(conn, manual_id, round.round_no, &rows)?;
        }
    }
    write_event::delete(conn, imported_id)?;
    link(conn, manual_id, &incoming, &copy.user_set)?;
    tracing::info!(imported_id, manual_id, "TCG+ copy merged into the hand-made event");
    Ok(())
}

/// The hand-made events dated `date`, each with its rounds.
pub(crate) fn candidates(conn: &Connection, date: &str) -> Result<Vec<Event>, StoreError> {
    let mut stmt = conn
        .prepare("SELECT id FROM event WHERE date = ?1 AND source = 'manual' ORDER BY id")
        .map_err(|e| db_error(&e))?;
    let ids: Vec<i64> = stmt
        .query_map([date], |r| r.get(0))
        .map_err(|e| db_error(&e))?
        .collect::<Result<_, _>>()
        .map_err(|e| db_error(&e))?;
    let mut events = Vec::with_capacity(ids.len());
    for id in ids {
        if let Some(event) = read::event(conn, id).map_err(|e| db_error(&e))? {
            events.push(event);
        }
    }
    Ok(events)
}
