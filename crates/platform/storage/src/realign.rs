/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 17:46:42.807383
+ Revised: 	2026/12/25 00:04:27.878676
*/

//! Putting an event's rounds back on TCG+'s numbers before a refresh. Deleting a round renumbers the later ones, and a
//! refresh matches rounds by number: without this, what the person entered on round 3 would land on TCG+'s round 2.
//! A round is recognised by its opponent (member number, else name), which TCG+ gives with every played round, or by
//! being a bye; an opponent met twice, by the order of the rounds. The rounds that can't be recognised move along with
//! the one before them.

use rusqlite::{Connection, params};
use timtapper_events::{Event, ImportedRound, Kind, Round, RoundField, Source, StoreError};

use crate::standings;
use crate::store::db_error;

/// What tells a round apart: who it was against, or that it was a bye.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mark<'a> {
    Opponent(&'a str),
    Bye,
}

/// The mark of a round: its opponent's member number, else their name; `None` when TCG+ told neither.
fn mark<'a>(kind: Kind, member: Option<&'a str>, name: Option<&'a str>) -> Option<Mark<'a>> {
    if kind == Kind::Bye {
        return Some(Mark::Bye);
    }
    let who = [member, name].into_iter().flatten().map(str::trim);
    who.into_iter().find(|text| !text.is_empty()).map(Mark::Opponent)
}

/// What tells a stored round apart, by TCG+'s own words only: a bye or a name the person entered says nothing of
/// which of TCG+'s rounds it is.
fn stored_mark(round: &Round) -> Option<Mark<'_>> {
    let theirs = |field| !round.user_set.contains(&field);
    let bye = round.kind == Kind::Bye;
    if round.source == Source::Manual || (bye && !theirs(RoundField::Kind)) {
        return None;
    }
    let name = round
        .opponent_name
        .as_deref()
        .filter(|_| theirs(RoundField::OpponentName));
    mark(round.kind, round.opponent_member.as_deref(), name)
}

fn incoming_mark(round: &ImportedRound) -> Option<Mark<'_>> {
    mark(
        round.kind,
        round.opponent_member.as_deref(),
        round.opponent_name.as_deref(),
    )
}

/// The rounds of TCG+'s that a stored round can be: their numbers, empty when it can't be told (no mark, a mark TCG+
/// doesn't give, or one kept here more often than TCG+ gives it).
fn numbers(round: &Round, stored: &[Round], incoming: &[ImportedRound]) -> Vec<u32> {
    let Some(wanted) = stored_mark(round) else {
        return Vec::new();
    };
    let theirs: Vec<u32> = incoming
        .iter()
        .filter(|r| incoming_mark(r) == Some(wanted))
        .map(|r| r.round_no)
        .collect();
    let here = stored.iter().filter(|r| stored_mark(r) == Some(wanted)).count();
    if here > theirs.len() { Vec::new() } else { theirs }
}

/// The highest number each told round can have, with room above it for the told ones that follow. `None` when they
/// come in another order than TCG+'s.
fn highest(told: &[Vec<u32>]) -> Option<Vec<u32>> {
    let mut below = u32::MAX;
    let mut found = Vec::with_capacity(told.len());
    for theirs in told.iter().rev() {
        if !theirs.is_empty() {
            below = theirs.iter().copied().filter(|n| *n < below).max()?;
        }
        found.push(below);
    }
    found.reverse();
    Some(found)
}

/// The number each stored round goes to, as (now, wanted), in order. An opponent met twice is told apart by the order
/// of the rounds; where that leaves a choice, the round moves with the one before it. `None` when the rounds don't line
/// up with TCG+'s by moving up alone: nothing is guessed then.
fn targets(stored: &[Round], incoming: &[ImportedRound]) -> Option<Vec<(u32, u32)>> {
    let told: Vec<Vec<u32>> = stored.iter().map(|r| numbers(r, stored, incoming)).collect();
    let highest = highest(&told)?;
    let mut shift = 0;
    let mut last = 0;
    let mut found = Vec::with_capacity(stored.len());
    for ((round, theirs), highest) in stored.iter().zip(&told).zip(highest) {
        let along = round.round_no + shift;
        let free = |n: &u32| *n > last && *n >= round.round_no && *n <= highest;
        let wanted = if theirs.is_empty() || (theirs.contains(&along) && free(&along)) {
            along
        } else {
            theirs.iter().copied().find(free)?
        };
        if wanted <= last {
            return None;
        }
        shift = wanted - round.round_no;
        last = wanted;
        found.push((round.round_no, wanted));
    }
    Some(found)
}

/// Moves the rounds of `event` that a deleted round shifted down back up to TCG+'s numbers, with their saved standings;
/// whether any moved.
pub(crate) fn realign(conn: &Connection, event: &Event, incoming: &[ImportedRound]) -> Result<bool, StoreError> {
    let Some(targets) = targets(&event.rounds, incoming) else {
        tracing::warn!(event_id = event.id, "the stored rounds don't line up with tcg plus's");
        return Ok(false);
    };
    let moves: Vec<(u32, u32)> = targets.into_iter().filter(|(from, to)| from != to).collect();
    let tables = tables_of(conn, event)?;
    move_rounds(conn, event.id, &moves, tables)?;
    Ok(!moves.is_empty())
}

/// Whose numbers an event's saved standings are under.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tables {
    /// The stored rounds': they move with them.
    Ours,
    /// TCG+'s: they are where they belong already.
    TcgPlus,
}

/// Up to 2.7.0 a deleted round left the later tables on TCG+'s numbers, so one is under a number past the last round.
fn tables_of(conn: &Connection, event: &Event) -> Result<Tables, StoreError> {
    let last = event.rounds.iter().map(|r| r.round_no).max().unwrap_or(0);
    let past = standings::last_round(conn, event.id)?.is_some_and(|table| table > last);
    Ok(if past { Tables::TcgPlus } else { Tables::Ours })
}

/// Moves rounds of event `event_id` up, each (now, wanted) in ascending order, with their saved standings when those
/// are under the same numbers.
pub(crate) fn move_rounds(
    conn: &Connection,
    event_id: i64,
    moves: &[(u32, u32)],
    tables: Tables,
) -> Result<(), StoreError> {
    // highest first: each number is free when it's taken (round numbers are unique per event)
    for &(from, to) in moves.iter().rev() {
        conn.execute(
            "UPDATE \"match\" SET round_no = ?1 WHERE event_id = ?2 AND round_no = ?3",
            params![to, event_id, from],
        )
        .map_err(|e| db_error(&e))?;
        if tables == Tables::Ours {
            standings::renumber(conn, event_id, (from, to))?;
        }
        tracing::info!(event_id, from, to, "round put back on its tcg plus number");
    }
    Ok(())
}
