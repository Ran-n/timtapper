/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:50:00.000000
+ Revised: 	2026/12/21 16:50:00.000000
*/

//! Which rounds of a linked event have a standings table stored, and the tables themselves: read through the store
//! only, and only as far as the screen needs (the latest table is one read; the list of rounds reads each table once).

use timtapper_events::{EventStore, ROUNDS_MAX, StandingRow, StoreError};

/// The round of a stored standings table, from 1.
pub type Round = u32;

/// The highest round with a stored table among the event's first `rounds` rounds, and that table; `None` when none is
/// stored. Probes from the last round down, so a finished event reads one table.
///
/// # Errors
/// [`StoreError::Database`] when the store can't be read.
pub fn latest_table(
    store: &impl EventStore,
    event_id: i64,
    rounds: usize,
) -> Result<Option<(Round, Vec<StandingRow>)>, StoreError> {
    for round in (1..=rounds_as_round(rounds)).rev() {
        let rows = store.standings(event_id, round)?;
        if !rows.is_empty() {
            return Ok(Some((round, rows)));
        }
    }
    Ok(None)
}

/// Every round among the event's first `rounds` with a stored table, in order.
///
/// # Errors
/// [`StoreError::Database`] when the store can't be read.
pub fn tabled_rounds(store: &impl EventStore, event_id: i64, rounds: usize) -> Result<Vec<Round>, StoreError> {
    let mut found = Vec::new();
    for round in 1..=rounds_as_round(rounds) {
        if !store.standings(event_id, round)?.is_empty() {
            found.push(round);
        }
    }
    Ok(found)
}

/// The rounds as the table numbers them: a count of rounds, which never exceeds a `u32` (the event's rounds are
/// capped far below that).
fn rounds_as_round(rounds: usize) -> Round {
    // capped to ROUNDS_MAX (64), so the conversion always holds; 0 only for a count past it, which is never asked
    Round::try_from(rounds.min(ROUNDS_MAX)).unwrap_or(0)
}
