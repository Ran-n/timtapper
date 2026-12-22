/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:25:00.000000
+ Revised: 	2026/12/22 19:47:45.734602
*/

//! Events, rounds and standings the tests of this crate build on. Names are fake.

use std::collections::BTreeSet;

use timtapper_events::{Event, EventType, Kind, Round, Source, StandingRow};

/// A round as TCG+ gives it: a table and an opponent's name, no leader yet.
#[must_use]
pub fn tcg_round(round_no: u32) -> Round {
    Round {
        round_no,
        kind: Kind::Swiss,
        opponent: None,
        best_of: 1,
        notes: String::new(),
        games: Vec::new(),
        source: Source::TcgPlus,
        table_no: Some("12".into()),
        opponent_name: Some("Alex Tester".into()),
        opponent_member: Some("000111".into()),
        user_set: BTreeSet::new(),
    }
}

/// An event gathered from TCG+, refreshed at `2026-12-21 10:00:00`, with one round.
#[must_use]
pub fn tcg_event() -> Event {
    Event {
        id: 1,
        name: "Store Tournament".into(),
        event_type: EventType::from_key("locals").expect("a type"),
        date: "2026-12-21".into(),
        leader: None,
        notes: String::new(),
        store: String::new(),
        rounds: vec![tcg_round(1)],
        placement: Some(3),
        players: Some(32),
        dropped: false,
        finished: false,
        set_code: None,
        source: Source::TcgPlus,
        tcg_plus_event_id: Some(9001),
        refreshed_at: Some("2026-12-21 10:00:00".into()),
        user_set: BTreeSet::new(),
    }
}

/// A manual event: typed by hand, no marks.
#[must_use]
pub fn manual_event() -> Event {
    Event {
        source: Source::Manual,
        tcg_plus_event_id: None,
        refreshed_at: None,
        rounds: Vec::new(),
        ..tcg_event()
    }
}

/// A standings table of `players` rows (fake names), the row `own` being the person's (1 = first).
#[must_use]
pub fn standing_rows(players: u32, own: u32) -> Vec<StandingRow> {
    (1..=players)
        .map(|position| StandingRow {
            position,
            rank: position,
            player_name: format!("Player {position}"),
            member: None,
            wins: 3,
            losses: 1,
            draws: 0,
            points: 9,
            omw: Some(50.0),
            ogw: Some(50.0),
            oomw: Some(50.0),
            is_self: position == own,
        })
        .collect()
}
