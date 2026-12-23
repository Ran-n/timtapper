/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:27:44.727970
+ Revised: 	2026/12/23 00:59:24.083295
*/

//! The rounds of an event gathered from TCG+: written when the event is created, and merged on a refresh. Only what the
//! person hasn't marked (`user_set`) takes the gathered value on a refresh.

use std::collections::BTreeSet;

use rusqlite::{Connection, params};
use timtapper_events::{
    Game, GameResult, ImportedRound, Kind, Refusal, Round, RoundAt, RoundField, Source, StoreError,
};

use crate::lookup::{optional_leader_id, round_id};
use crate::store::db_error;
use crate::write_round;

/// The best-of a round is stored with: a bye's is 1 (it has no games), a played round's is the one it was gathered with.
pub(crate) fn stored_best_of(kind: Kind, best_of: u8) -> u8 {
    if kind == Kind::Bye { 1 } else { best_of }
}

/// How many games a round holds: one per game number of its best of, none for a bye.
fn game_count(kind: Kind, best_of: u8) -> u8 {
    if kind == Kind::Bye {
        0
    } else {
        stored_best_of(kind, best_of)
    }
}

/// Refuses a bye with an opponent, and a game past the round's best of.
pub(crate) fn check_gathered(round: &ImportedRound) -> Result<(), StoreError> {
    if round.kind == Kind::Bye && round.opponent.is_some() {
        return Err(Refusal::ByeHasNoOpponent.into());
    }
    let best_of = stored_best_of(round.kind, round.best_of);
    match round.games.iter().find(|g| g.game_no > best_of) {
        Some(extra) => Err(Refusal::NoSuchGame {
            game_no: extra.game_no,
            best_of,
        }
        .into()),
        None => Ok(()),
    }
}

/// Stores a gathered round of event `event_id` with its games.
pub(crate) fn insert(conn: &Connection, event_id: i64, round: &ImportedRound) -> Result<(), StoreError> {
    check_gathered(round)?;
    let best_of = stored_best_of(round.kind, round.best_of);
    let opponent_id = optional_leader_id(conn, round.opponent.as_deref())?;
    conn.execute(
        "INSERT INTO \"match\" (event_id, round_no, kind, opponent_leader_id, best_of, source, table_no,
            opponent_name, opponent_member)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            event_id,
            round.round_no,
            round.kind.key(),
            opponent_id,
            best_of,
            Source::TcgPlus.key(),
            round.table_no,
            round.opponent_name,
            round.opponent_member
        ],
    )
    .map_err(|e| db_error(&e))?;
    let match_id = conn.last_insert_rowid();
    write_round::add_games_up_to(conn, match_id, game_count(round.kind, best_of))?;
    let gathered = GatheredGames {
        games: &round.games,
        count: game_count(round.kind, best_of),
        kept: &BTreeSet::new(),
    };
    write_gathered_games(conn, match_id, &gathered)
}

/// What TCG+ gives of a round's games: the games, how many the round holds, and the marks the person made (a game's
/// result or turn order they changed stays as it is).
struct GatheredGames<'a> {
    games: &'a [Game],
    count: u8,
    kept: &'a BTreeSet<RoundField>,
}

/// Merges a refresh of a round the event already holds (`stored`): the kind, best of, opponent and games the person
/// hasn't marked take the gathered values; the table and the opponent's number always do, the opponent's name unless
/// the person typed or changed it.
/// The opponent's name a merged round holds: the person's when they typed or changed it, else TCG+'s.
fn merged_name(stored: &Round, incoming: &ImportedRound) -> Option<String> {
    if stored.user_set.contains(&RoundField::OpponentName) {
        stored.opponent_name.clone()
    } else {
        incoming.opponent_name.clone()
    }
}

/// The kind, best of and opponent a merged round holds: each one the person's where they marked it, else the gathered
/// value. A bye has no opponent.
fn merged_shape(stored: &Round, incoming: &ImportedRound) -> (Kind, u8, Option<String>) {
    let kept = &stored.user_set;
    let kind = if kept.contains(&RoundField::Kind) {
        stored.kind
    } else {
        incoming.kind
    };
    let best_of = if kept.contains(&RoundField::BestOf) {
        stored.best_of
    } else {
        incoming.best_of
    };
    let opponent = if kept.contains(&RoundField::Opponent) {
        stored.opponent.as_ref().map(|l| l.code.clone())
    } else {
        incoming.opponent.clone()
    };
    let opponent = if kind == Kind::Bye { None } else { opponent };
    (kind, stored_best_of(kind, best_of), opponent)
}

pub(crate) fn merge(
    conn: &Connection,
    event_id: i64,
    incoming: &ImportedRound,
    stored: &Round,
) -> Result<(), StoreError> {
    check_gathered(incoming)?;
    let id = round_id(
        conn,
        RoundAt {
            event_id,
            round_no: stored.round_no,
        },
    )?;
    let (kind, best_of, opponent) = merged_shape(stored, incoming);
    let opponent_id = optional_leader_id(conn, opponent.as_deref())?;
    // games past the new best of go first: the trigger refuses a best of below a game the round still holds
    write_round::drop_games_after(conn, id, game_count(kind, best_of))?;
    conn.execute(
        "UPDATE \"match\" SET kind = ?1, best_of = ?2, opponent_leader_id = ?3, table_no = ?4,
            opponent_name = ?5, opponent_member = ?6 WHERE id = ?7",
        params![
            kind.key(),
            best_of,
            opponent_id,
            incoming.table_no,
            merged_name(stored, incoming),
            incoming.opponent_member,
            id
        ],
    )
    .map_err(|e| db_error(&e))?;
    write_round::add_games_up_to(conn, id, game_count(kind, best_of))?;
    let gathered = GatheredGames {
        games: &incoming.games,
        count: game_count(kind, best_of),
        kept: &stored.user_set,
    };
    write_gathered_games(conn, id, &gathered)
}

/// Writes the gathered result and turn order of each game of round `match_id`, as they came (none where TCG+ gives
/// none). A result the person changed, and a turn order they entered, are left as they are: the dice never block the
/// result, and a result never blocks the dice.
fn write_gathered_games(conn: &Connection, match_id: i64, gathered: &GatheredGames) -> Result<(), StoreError> {
    for game_no in 1..=gathered.count {
        let game = gathered
            .games
            .iter()
            .find(|g| g.game_no == game_no)
            .copied()
            .unwrap_or(Game {
                game_no,
                ..Game::default()
            });
        if !gathered.kept.contains(&RoundField::Results(game_no)) {
            conn.execute(
                "UPDATE game SET result = ?1 WHERE match_id = ?2 AND game_no = ?3",
                params![game.result.map(GameResult::letter), match_id, game_no],
            )
            .map_err(|e| db_error(&e))?;
        }
        if !gathered.kept.contains(&RoundField::TurnOrder(game_no)) {
            conn.execute(
                "UPDATE game SET went_first = ?1, chose_turn = ?2 WHERE match_id = ?3 AND game_no = ?4",
                params![game.went_first, game.chose_turn, match_id, game_no],
            )
            .map_err(|e| db_error(&e))?;
        }
    }
    Ok(())
}
