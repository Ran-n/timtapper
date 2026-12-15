/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:39:26.215701
+ Revised: 	2026/12/15 11:36:57.748736
*/

//! Reading events with their rounds and games: three queries, joined in memory, newest event first.

use std::collections::HashMap;

use rusqlite::{Connection, Row};
use timtapper_events::{Event, EventType, Game, GameResult, Kind, LeaderRef, Round};

const EVENTS: &str = "SELECT e.id, e.name, t.key, e.date, l.code, l.name, e.notes, e.placement, e.players,
        e.dropped, s.code
    FROM event e JOIN event_type t ON t.id = e.event_type_id
    LEFT JOIN leader l ON l.id = e.leader_id LEFT JOIN card_set s ON s.id = e.set_id
    WHERE ?1 IS NULL OR e.id = ?1
    ORDER BY e.date DESC, e.id DESC";

const ROUNDS: &str = "SELECT m.id, m.event_id, m.round_no, m.kind, l.code, l.name, m.best_of, m.notes
    FROM \"match\" m LEFT JOIN leader l ON l.id = m.opponent_leader_id
    WHERE ?1 IS NULL OR m.event_id = ?1 ORDER BY m.event_id, m.round_no";

const GAMES: &str = "SELECT g.match_id, g.game_no, g.result, g.went_first, g.chose_turn
    FROM game g JOIN \"match\" m ON m.id = g.match_id
    WHERE ?1 IS NULL OR m.event_id = ?1 ORDER BY g.match_id, g.game_no";

/// Every event, its rounds and their games.
pub(crate) fn events(conn: &Connection) -> rusqlite::Result<Vec<Event>> {
    scoped(conn, None)
}

/// One event, its rounds and their games; `None` when no event has this id.
pub(crate) fn event(conn: &Connection, id: i64) -> rusqlite::Result<Option<Event>> {
    Ok(scoped(conn, Some(id))?.pop())
}

/// The events `only` names (every event for `None`).
fn scoped(conn: &Connection, only: Option<i64>) -> rusqlite::Result<Vec<Event>> {
    let mut games = games_by_round(conn, only)?;
    let mut rounds: HashMap<i64, Vec<Round>> = HashMap::new();
    let mut stmt = conn.prepare(ROUNDS)?;
    let rows = stmt.query_map([only], |row| {
        Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?, round(row)?))
    })?;
    for row in rows {
        let (round_id, event_id, mut round) = row?;
        round.games = games.remove(&round_id).unwrap_or_default();
        rounds.entry(event_id).or_default().push(round);
    }
    let mut stmt = conn.prepare(EVENTS)?;
    let events = stmt.query_map([only], |row| event_row(row, &mut rounds))?;
    events.collect()
}

fn games_by_round(conn: &Connection, only: Option<i64>) -> rusqlite::Result<HashMap<i64, Vec<Game>>> {
    let mut by_round: HashMap<i64, Vec<Game>> = HashMap::new();
    let mut stmt = conn.prepare(GAMES)?;
    let rows = stmt.query_map([only], |row| {
        let result: Option<String> = row.get(2)?;
        // no result is NULL; a letter that is no result is a damaged row, which fails the read rather than show
        // the game as unplayed
        let result = result
            .as_deref()
            .map(|letter| GameResult::from_letter(letter).ok_or_else(|| invalid(2, "game result", letter)))
            .transpose()?;
        let game = Game {
            game_no: row.get(1)?,
            result,
            went_first: row.get(3)?,
            chose_turn: row.get(4)?,
        };
        Ok((row.get::<_, i64>(0)?, game))
    })?;
    for row in rows {
        let (round_id, game) = row?;
        by_round.entry(round_id).or_default().push(game);
    }
    Ok(by_round)
}

fn leader(row: &Row, code_at: usize) -> rusqlite::Result<Option<LeaderRef>> {
    let code: Option<String> = row.get(code_at)?;
    let name: Option<String> = row.get(code_at + 1)?;
    Ok(code.map(|code| LeaderRef {
        name: name.unwrap_or_else(|| code.clone()),
        code,
    }))
}

fn invalid(column: usize, what: &str, value: &str) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(
        column,
        rusqlite::types::Type::Text,
        format!("unknown {what} {value:?}").into(),
    )
}

fn round(row: &Row) -> rusqlite::Result<Round> {
    let kind: String = row.get(3)?;
    Ok(Round {
        round_no: row.get(2)?,
        kind: Kind::from_key(&kind).ok_or_else(|| invalid(3, "round kind", &kind))?,
        opponent: leader(row, 4)?,
        best_of: row.get(6)?,
        notes: row.get(7)?,
        games: Vec::new(),
    })
}

fn event_row(row: &Row, rounds: &mut HashMap<i64, Vec<Round>>) -> rusqlite::Result<Event> {
    let id: i64 = row.get(0)?;
    let type_key: String = row.get(2)?;
    Ok(Event {
        id,
        name: row.get(1)?,
        event_type: EventType::from_key(&type_key).ok_or_else(|| invalid(2, "event type", &type_key))?,
        date: row.get(3)?,
        leader: leader(row, 4)?,
        notes: row.get(6)?,
        rounds: rounds.remove(&id).unwrap_or_default(),
        placement: row.get(7)?,
        players: row.get(8)?,
        dropped: row.get(9)?,
        set_code: row.get(10)?,
    })
}
