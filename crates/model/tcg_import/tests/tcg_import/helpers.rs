/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 15:15:16.501986
+ Revised: 	2026/12/23 03:08:14.742134
*/

//! Builders for the answers the mapping reads (no real names or numbers: every name is made up).

use timtapper_tcg_import::{Games, Outcome, Stages, TcgEvent, TcgOpponent, TcgRound, TcgRow};

/// A Swiss-then-cut Bo1 event that is still running, with no rounds.
pub fn running(id: i64) -> TcgEvent {
    TcgEvent {
        id,
        refreshed_at: "2026-12-21 12:00:00".into(),
        series_title: Some("Regionals".into()),
        organizer: Some("Store A".into()),
        place: None,
        start: Some("2026-12-13 10:00:00".into()),
        applicants: Some(57),
        games: Some(Games::One),
        stages: Stages::SwissThenCut,
        swiss_rounds: Some(4),
        outcome: Outcome::Running,
        rounds: Vec::new(),
        standings: Vec::new(),
        leader: None,
    }
}

/// The same event, over.
pub fn finished(id: i64) -> TcgEvent {
    TcgEvent {
        outcome: Outcome::Finished,
        ..running(id)
    }
}

/// A round against a named opponent with `won` and the game counts.
pub fn played(number: u32, won: Option<bool>, wins: u32, losses: u32) -> TcgRound {
    TcgRound {
        round_no: Some(number),
        table: Some(number.to_string()),
        opponent: TcgOpponent::Player {
            name: Some(format!("Player {number}")),
            member: Some("0000000002".into()),
        },
        won,
        wins,
        losses,
        draws: 0,
    }
}

/// A standings row of another player.
pub fn row(rank: u32) -> TcgRow {
    TcgRow {
        rank: Some(rank),
        name: Some(format!("Player {rank}")),
        member: Some("0000000001".into()),
        wins: 3,
        losses: 1,
        draws: 0,
        points: 9,
        omw: Some(0.583),
        ogw: Some(0.563),
        oomw: Some(0.624),
        is_self: false,
    }
}

/// A standings row of the player's own.
pub fn own(rank: u32) -> TcgRow {
    TcgRow {
        is_self: true,
        ..row(rank)
    }
}

/// Any leader code is in the catalogue.
pub fn every_leader(_: &str) -> bool {
    true
}

/// No leader code is in the catalogue.
pub fn no_leader(_: &str) -> bool {
    false
}

/// No set is known for the day (the catalogue has no set that began by then).
pub fn no_set(_: &str) -> Option<String> {
    None
}
