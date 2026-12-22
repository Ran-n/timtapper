/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:39:26.215701
+ Revised: 	2026/12/22 19:47:45.446887
*/

//! Reading events with their rounds, games and marks: five queries, joined in memory, newest event first.

use std::collections::{BTreeSet, HashMap};

use rusqlite::{Connection, Row};
use timtapper_events::{Event, EventField, EventType, Game, GameResult, Kind, LeaderRef, Round, RoundField, Source};

const EVENTS: &str = "SELECT e.id, e.name, t.key, e.date, l.code, l.name, e.notes, e.placement, e.players,
        e.dropped, s.code, e.source, e.tcg_plus_event_id, e.refreshed_at, e.finished, e.store
    FROM event e JOIN event_type t ON t.id = e.event_type_id
    LEFT JOIN leader l ON l.id = e.leader_id LEFT JOIN card_set s ON s.id = e.set_id
    WHERE ?1 IS NULL OR e.id = ?1
    ORDER BY e.date DESC, e.id DESC";

const ROUNDS: &str = "SELECT m.id, m.event_id, m.round_no, m.kind, l.code, l.name, m.best_of, m.notes,
        m.source, m.table_no, m.opponent_name, m.opponent_member
    FROM \"match\" m LEFT JOIN leader l ON l.id = m.opponent_leader_id
    WHERE ?1 IS NULL OR m.event_id = ?1 ORDER BY m.event_id, m.round_no";

const GAMES: &str = "SELECT g.match_id, g.game_no, g.result, g.went_first, g.chose_turn
    FROM game g JOIN \"match\" m ON m.id = g.match_id
    WHERE ?1 IS NULL OR m.event_id = ?1 ORDER BY g.match_id, g.game_no";

const EVENT_MARKS: &str = "SELECT entity_id, field FROM user_edit
    WHERE entity = 'event' AND (?1 IS NULL OR entity_id = ?1)";

const ROUND_MARKS: &str = "SELECT u.entity_id, u.field FROM user_edit u JOIN \"match\" m ON m.id = u.entity_id
    WHERE u.entity = 'match' AND (?1 IS NULL OR m.event_id = ?1)";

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
    let mut round_marks = marks(conn, ROUND_MARKS, only, RoundField::from_key)?;
    let mut rounds: HashMap<i64, Vec<Round>> = HashMap::new();
    let mut stmt = conn.prepare(ROUNDS)?;
    let rows = stmt.query_map([only], |row| {
        Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?, round(row)?))
    })?;
    for row in rows {
        let (round_id, event_id, mut round) = row?;
        round.games = games.remove(&round_id).unwrap_or_default();
        round.user_set = round_marks.remove(&round_id).unwrap_or_default();
        rounds.entry(event_id).or_default().push(round);
    }
    let mut event_marks = marks(conn, EVENT_MARKS, only, EventField::from_key)?;
    let mut stmt = conn.prepare(EVENTS)?;
    let events = stmt.query_map([only], |row| event_row(row, &mut rounds, &mut event_marks))?;
    events.collect()
}

/// The marks `sql` lists: each row an entity id and a field key, the fields by id.
fn marks<F: Ord>(
    conn: &Connection,
    sql: &str,
    only: Option<i64>,
    parse: fn(&str) -> Option<F>,
) -> rusqlite::Result<HashMap<i64, BTreeSet<F>>> {
    let mut stmt = conn.prepare(sql)?;
    let rows = stmt.query_map([only], |row| {
        let key: String = row.get(1)?;
        // a mark naming no field is a damaged row, which fails the read rather than drop the mark silently
        let field = parse(&key).ok_or_else(|| invalid(1, "marked field", &key))?;
        Ok((row.get::<_, i64>(0)?, field))
    })?;
    let mut out: HashMap<i64, BTreeSet<F>> = HashMap::new();
    for row in rows {
        let (id, field) = row?;
        out.entry(id).or_default().insert(field);
    }
    Ok(out)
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

fn source(row: &Row, at: usize) -> rusqlite::Result<Source> {
    let key: String = row.get(at)?;
    Source::from_key(&key).ok_or_else(|| invalid(at, "source", &key))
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
        source: source(row, 8)?,
        table_no: row.get(9)?,
        opponent_name: row.get(10)?,
        opponent_member: row.get(11)?,
        user_set: BTreeSet::new(),
    })
}

fn event_row(
    row: &Row,
    rounds: &mut HashMap<i64, Vec<Round>>,
    event_marks: &mut HashMap<i64, BTreeSet<EventField>>,
) -> rusqlite::Result<Event> {
    let id: i64 = row.get(0)?;
    let type_key: String = row.get(2)?;
    Ok(Event {
        id,
        name: row.get(1)?,
        event_type: EventType::from_key(&type_key).ok_or_else(|| invalid(2, "event type", &type_key))?,
        date: row.get(3)?,
        leader: leader(row, 4)?,
        notes: row.get(6)?,
        store: row.get(15)?,
        rounds: rounds.remove(&id).unwrap_or_default(),
        placement: row.get(7)?,
        players: row.get(8)?,
        dropped: row.get(9)?,
        set_code: row.get(10)?,
        source: source(row, 11)?,
        tcg_plus_event_id: row.get(12)?,
        refreshed_at: row.get(13)?,
        finished: row.get(14)?,
        user_set: event_marks.remove(&id).unwrap_or_default(),
    })
}
