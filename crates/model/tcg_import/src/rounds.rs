/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 15:01:12.111731
+ Revised: 	2026/12/21 15:24:53.465228
*/

//! The player's rounds of an event: each one's kind (Swiss, top cut or bye), its games and its opponent's names. A
//! round with no usable number is skipped and counted, as is a second round with the same number.

use std::collections::BTreeSet;

use timtapper_events::{ImportedRound, Kind};

use crate::{
    games::games_of,
    input::{Games, Stages, TcgEvent, TcgOpponent, TcgRound},
};

/// The rounds mapped, and how many were skipped or had a result that contradicts TCG+'s own result.
pub struct RoundsOut {
    /// The rounds, in order from 1.
    pub rounds: Vec<ImportedRound>,
    /// Rounds with no usable number (none, zero, or a number already taken).
    pub skipped: u32,
    /// Rounds whose counts give the other result than TCG+'s (TCG+'s result is kept).
    pub contradicted: u32,
}

/// The best of every match of the event: from the standings' rules, else from the counts (a round of more than one
/// game makes it best of three).
fn best_of_of(input: &TcgEvent) -> u8 {
    match input.games {
        Some(Games::Three) => 3,
        None if input.rounds.iter().any(|r| r.wins + r.losses + r.draws > 1) => 3,
        Some(Games::One) | None => 1,
    }
}

/// The kind of a round: a bye, a top-cut round (every round of a bracket, or past the Swiss rounds), else Swiss.
fn kind_of(input: &TcgEvent, number: u32, round: &TcgRound) -> Kind {
    if round.opponent == TcgOpponent::Bye {
        return Kind::Bye;
    }
    match input.stages {
        Stages::BracketOnly => Kind::TopCut,
        Stages::SwissThenCut if input.swiss_rounds.is_some_and(|swiss| number > swiss) => Kind::TopCut,
        Stages::SwissOnly | Stages::SwissThenCut => Kind::Swiss,
    }
}

/// One round mapped under its number, and whether its counts contradict TCG+'s result.
fn round_of(input: &TcgEvent, best_of: u8, number: u32, round: &TcgRound) -> (ImportedRound, bool) {
    let kind = kind_of(input, number, round);
    let (names, games, contradicted) = if kind == Kind::Bye {
        (None, Vec::new(), false)
    } else {
        let (games, contradicted) = games_of(best_of, round.wins, round.losses + round.draws, round.won);
        let names = match &round.opponent {
            TcgOpponent::Player { name, member } => Some((name.clone(), member.clone())),
            _ => None,
        };
        (names, games, contradicted)
    };
    let (opponent_name, opponent_member) = names.unwrap_or_default();
    let mapped = ImportedRound {
        round_no: number,
        kind,
        opponent: None,
        best_of: if kind == Kind::Bye { 1 } else { best_of },
        games,
        table_no: round.table.clone(),
        opponent_name,
        opponent_member,
    };
    (mapped, contradicted)
}

/// Every round of the event, mapped in order from 1.
#[must_use]
pub fn rounds_of(input: &TcgEvent) -> RoundsOut {
    let best_of = best_of_of(input);
    let mut taken = BTreeSet::new();
    let mut numbered: Vec<(u32, &TcgRound)> = Vec::new();
    let mut skipped = 0;
    for round in &input.rounds {
        match round.round_no {
            Some(number) if number >= 1 && taken.insert(number) => numbered.push((number, round)),
            _ => skipped += 1,
        }
    }
    numbered.sort_by_key(|(number, _)| *number);
    let mut contradicted = 0;
    let rounds = numbered
        .into_iter()
        .map(|(number, round)| {
            let (mapped, clash) = round_of(input, best_of, number, round);
            contradicted += u32::from(clash);
            mapped
        })
        .collect();
    RoundsOut {
        rounds,
        skipped,
        contradicted,
    }
}
