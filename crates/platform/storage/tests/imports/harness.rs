/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:27:45.026460
+ Revised: 	2026/12/23 03:08:15.763714
*/

//! Shared helpers: a store on a copy of the Python fixture (its 138 leaders are there), and gathered events to store.

use std::path::PathBuf;

use timtapper_events::{EventType, Game, GameResult, ImportedEvent, ImportedRound, Kind, NewEvent};
use timtapper_storage::SqliteStore;

pub const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/python-0006.db");
pub const LEADER: &str = "OP01-001";
pub const OTHER: &str = "OP01-060";
pub const TCG_ID: i64 = 1_234_567;
pub const REFRESHED: &str = "2026-12-20 18:30:00";

/// A store opened on a copy of the fixture in `dir`.
pub fn store_in(dir: &std::path::Path) -> SqliteStore {
    let path: PathBuf = dir.join("timtapper.db");
    std::fs::copy(FIXTURE, &path).expect("copy the fixture");
    SqliteStore::open(&path).expect("opens")
}

/// A played round `round_no` the way TCG+ gives it: no leader picked, one game won, the table and opponent known.
pub fn round(round_no: u32) -> ImportedRound {
    ImportedRound {
        round_no,
        kind: Kind::Swiss,
        opponent: None,
        best_of: 1,
        games: vec![Game {
            game_no: 1,
            result: Some(GameResult::Win),
            ..Game::default()
        }],
        table_no: Some(round_no.to_string()),
        opponent_name: Some("Sample Player".into()),
        opponent_member: Some("1000001".into()),
    }
}

/// A gathered event with `rounds` rounds, placed 5th of 24.
pub fn gathered(rounds: u32) -> ImportedEvent {
    ImportedEvent {
        tcg_plus_event_id: TCG_ID,
        refreshed_at: REFRESHED.into(),
        name: "Store Treasure Cup".into(),
        event_type: EventType::from_key("store_treasure_cup").expect("a type"),
        date: "2026-12-20".into(),
        leader: Some(LEADER.into()),
        notes: String::new(),
        store: String::new(),
        place: None,
        placement: Some(5),
        players: Some(24),
        dropped: false,
        finished: true,
        set_code: Some("OP16".into()),
        rounds: (1..=rounds).map(round).collect(),
    }
}

/// A manually typed event, for the rules that keep manual rows apart.
pub fn manual() -> NewEvent {
    NewEvent {
        name: "Typed by hand".into(),
        event_type: EventType::from_key("locals").expect("a type"),
        date: "2026-12-19".into(),
        leader: None,
    }
}

/// A standings row of the round's table: `position` and `rank` as given, two wins and a loss, the match-win rates.
pub fn row(position: u32, rank: u32, name: &str) -> timtapper_events::StandingRow {
    timtapper_events::StandingRow {
        position,
        rank,
        player_name: name.into(),
        member: Some(format!("100000{position}")),
        wins: 2,
        losses: 1,
        draws: 0,
        points: 6,
        omw: Some(58.3),
        ogw: None,
        oomw: Some(62.4),
        is_self: false,
    }
}

/// The same row, as the person's own.
pub fn own(position: u32, rank: u32, name: &str) -> timtapper_events::StandingRow {
    timtapper_events::StandingRow {
        is_self: true,
        ..row(position, rank, name)
    }
}
