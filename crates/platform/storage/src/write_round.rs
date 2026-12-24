/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:39:26.609677
+ Revised: 	2026/12/25 00:04:28.066719
*/

//! Adding, changing and deleting rounds and changing games, as `EventRepository.add_round`, `update_round`,
//! `update_game` and `delete_round` do in the Python app.

use std::collections::BTreeSet;

use rusqlite::{Connection, ToSql, params};
use timtapper_events::{
    Game, GameChange, GameResult, NewRound, Refusal, Round, RoundAt, RoundChange, RoundField, StoreError, check_game,
    plan_new_round, plan_round_change,
};

use crate::lookup::{existing_event, optional_leader_id, round_id};
use crate::store::db_error;

/// Adds a last round to event `event_id`; returns its number.
pub(crate) fn add(conn: &Connection, event_id: i64, new: &NewRound) -> Result<u32, StoreError> {
    let plan = plan_new_round(new)?;
    existing_event(conn, event_id)?;
    let opponent = optional_leader_id(conn, plan.opponent.as_deref())?;
    let last: u32 = conn
        .query_row(
            "SELECT COALESCE(MAX(round_no), 0) FROM \"match\" WHERE event_id = ?1",
            [event_id],
            |r| r.get(0),
        )
        .map_err(|e| db_error(&e))?;
    check_room(last)?;
    conn.execute(
        "INSERT INTO \"match\" (event_id, round_no, kind, opponent_leader_id, best_of) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![event_id, last + 1, plan.kind.key(), opponent, plan.best_of],
    )
    .map_err(|e| db_error(&e))?;
    set_games(conn, conn.last_insert_rowid(), plan.games.unwrap_or(0))?;
    tracing::info!(
        event_id,
        round_no = last + 1,
        kind = plan.kind.key(),
        best_of = plan.best_of,
        "round added"
    );
    Ok(last + 1)
}

/// Refuses a round past [`timtapper_events::ROUNDS_MAX`] (`last` is the highest round number, rounds being numbered
/// from 1 without gaps): a backup with more couldn't be restored.
fn check_room(last: u32) -> Result<(), StoreError> {
    if usize::try_from(last).is_ok_and(|n| n < timtapper_events::ROUNDS_MAX) {
        Ok(())
    } else {
        Err(StoreError::Refused(Refusal::TooManyRounds))
    }
}

/// Changes the round at `at`, which reads `now` before the change, and marks the fields it really changes as the
/// person's when the round came from TCG+.
pub(crate) fn update(conn: &Connection, (at, now): (RoundAt, &Round), change: &RoundChange) -> Result<(), StoreError> {
    let plan = plan_round_change(now, change)?;
    let opponent = optional_leader_id(conn, plan.opponent.as_deref())?;
    let id = round_id(conn, at)?;
    // games past the new best of go first: the trigger refuses a best of below a game the round still holds
    if let Some(games) = plan.games {
        drop_games_after(conn, id, games)?;
    }
    conn.execute(
        "UPDATE \"match\" SET kind = ?1, opponent_leader_id = ?2, best_of = ?3 WHERE id = ?4",
        params![plan.kind.key(), opponent, plan.best_of, id],
    )
    .map_err(|e| db_error(&e))?;
    if let Some(notes) = &change.notes {
        conn.execute("UPDATE \"match\" SET notes = ?1 WHERE id = ?2", params![notes, id])
            .map_err(|e| db_error(&e))?;
    }
    if let Some(name) = &plan.opponent_name {
        conn.execute(
            "UPDATE \"match\" SET opponent_name = ?1 WHERE id = ?2",
            params![name, id],
        )
        .map_err(|e| db_error(&e))?;
    }
    if let Some(games) = plan.games {
        add_games_up_to(conn, id, games)?;
    }
    crate::user_edit::mark_round(conn, id, now, &change.touched(now, &plan))?;
    tracing::info!(event_id = at.event_id, round_no = at.round_no, "round updated");
    Ok(())
}

/// The marks a change to game `game_no` makes: its result when the result changes, its turn order when the die roll,
/// who chose or the order changes. Dice entered by hand never mark the result, so TCG+'s result still arrives.
fn game_marks(change: GameChange, before: Game, game_no: u8) -> BTreeSet<RoundField> {
    let mut marks = BTreeSet::new();
    if change.result.is_some_and(|result| result != before.result) {
        marks.insert(RoundField::Results(game_no));
    }
    let turn_order_changed = change.went_first.is_some_and(|went| went != before.went_first)
        || change.chose_turn.is_some_and(|chose| chose != before.chose_turn);
    if turn_order_changed {
        marks.insert(RoundField::TurnOrder(game_no));
    }
    marks
}

/// Gives round `id` exactly games 1 to `count`: missing ones added empty, later ones (and what they held) removed.
fn set_games(conn: &Connection, id: i64, count: u8) -> Result<(), StoreError> {
    drop_games_after(conn, id, count)?;
    add_games_up_to(conn, id, count)
}

/// Removes the games of round `id` numbered past `count`.
pub(crate) fn drop_games_after(conn: &Connection, id: i64, count: u8) -> Result<(), StoreError> {
    conn.execute(
        "DELETE FROM game WHERE match_id = ?1 AND game_no > ?2",
        params![id, count],
    )
    .map(|_| ())
    .map_err(|e| db_error(&e))
}

/// Adds the empty games of round `id` numbered 1 to `count` that it doesn't hold yet; the ones it has are kept.
pub(crate) fn add_games_up_to(conn: &Connection, id: i64, count: u8) -> Result<(), StoreError> {
    for game_no in 1..=count {
        conn.execute(
            // a game already there is kept; any other refusal (a broken CHECK) is an error, never skipped
            "INSERT INTO game (match_id, game_no) VALUES (?1, ?2) ON CONFLICT (match_id, game_no) DO NOTHING",
            params![id, game_no],
        )
        .map_err(|e| db_error(&e))?;
    }
    Ok(())
}

/// Changes game `game_no` of the round at `at`, which reads `now` before the change.
pub(crate) fn update_game(
    conn: &Connection,
    (at, now): (RoundAt, &Round),
    game_no: u8,
    change: GameChange,
) -> Result<(), StoreError> {
    check_game(now, game_no)?;
    let id = round_id(conn, at)?;
    // rounds stored before their games were created have none yet
    conn.execute(
        // a game already there is kept; any other refusal (a broken CHECK) is an error, never skipped
        "INSERT INTO game (match_id, game_no) VALUES (?1, ?2) ON CONFLICT (match_id, game_no) DO NOTHING",
        params![id, game_no],
    )
    .map_err(|e| db_error(&e))?;
    let mut sets: Vec<(&str, Box<dyn ToSql>)> = Vec::new();
    if let Some(result) = change.result {
        sets.push(("result", Box::new(result.map(GameResult::letter))));
    }
    if let Some(went_first) = change.went_first {
        sets.push(("went_first", Box::new(went_first)));
    }
    if let Some(chose_turn) = change.chose_turn {
        sets.push(("chose_turn", Box::new(chose_turn)));
    }
    for (column, value) in &sets {
        let sql = format!("UPDATE game SET {column} = ?1 WHERE match_id = ?2 AND game_no = ?3");
        conn.execute(&sql, params![value, id, game_no])
            .map_err(|e| db_error(&e))?;
    }
    let marks = game_marks(change, now.game(game_no), game_no);
    if !marks.is_empty() {
        crate::user_edit::mark_round(conn, id, now, &marks)?;
    }
    tracing::info!(event_id = at.event_id, round_no = at.round_no, game_no, "game updated");
    Ok(())
}

/// Deletes the round at `at` with its saved standings, and renumbers the later ones (and theirs), so rounds stay 1 to n.
pub(crate) fn delete(conn: &Connection, at: RoundAt) -> Result<(), StoreError> {
    let id = round_id(conn, at)?;
    conn.execute("DELETE FROM \"match\" WHERE id = ?1", [id])
        .map_err(|e| db_error(&e))?;
    crate::standings::clear(conn, at.event_id, at.round_no)?;
    let later: Vec<(i64, u32)> = {
        let mut stmt = conn
            .prepare("SELECT id, round_no FROM \"match\" WHERE event_id = ?1 AND round_no > ?2 ORDER BY round_no")
            .map_err(|e| db_error(&e))?;
        let ids = stmt
            .query_map(params![at.event_id, at.round_no], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(|e| db_error(&e))?;
        ids.collect::<Result<_, _>>().map_err(|e| db_error(&e))?
    };
    // one at a time, lowest first: each number is free when it's taken (round numbers are unique per event)
    for (id, number) in later {
        conn.execute("UPDATE \"match\" SET round_no = round_no - 1 WHERE id = ?1", [id])
            .map_err(|e| db_error(&e))?;
        crate::standings::renumber(conn, at.event_id, (number, number - 1))?;
    }
    tracing::info!(event_id = at.event_id, round_no = at.round_no, "round deleted");
    Ok(())
}
