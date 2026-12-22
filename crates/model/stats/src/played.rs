/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:02:26.801711
+ Revised: 	2026/12/22 19:33:11.308102
*/

//! The decided matches and games of a list of events, in the order they were played.

use timtapper_events::{Event, GameResult, Kind, LeaderRef};

use crate::Filters;

/// When a match was played: event date (`YYYY-MM-DD`, so it sorts as text), event id, round number.
pub type MatchOrder = (String, i64, u32);

/// When a game was played: a match's order plus the game number.
pub type GameOrder = (String, i64, u32, u8);

/// A decided round against someone (never a bye).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchResult {
    /// Your leader's card code, when noted.
    pub own_leader: Option<String>,
    /// The opponent's leader, when noted.
    pub opponent: Option<LeaderRef>,
    /// The opponent's name, as the round has it (personal data: never logged).
    pub opponent_name: Option<String>,
    /// The opponent's TCG+ member number, when the round has one (personal data: never logged).
    pub opponent_member: Option<String>,
    /// Won or lost.
    pub result: GameResult,
    /// The event's id.
    pub event_id: i64,
    /// The chronological sort key.
    pub order: MatchOrder,
}

/// A decided game of a round.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GamePlayed {
    /// The opponent's leader, when noted.
    pub opponent: Option<LeaderRef>,
    /// Won or lost.
    pub result: GameResult,
    /// Whether you went first, when noted.
    pub went_first: Option<bool>,
    /// Whether you chose the turn order: noted, or by the rules in later games.
    pub chose_turn: Option<bool>,
    /// The die decided who chose (game 1 of a Swiss round).
    pub die_decided: bool,
    /// The chronological sort key.
    pub order: GameOrder,
}

/// Every decided round played against someone (no byes) of the events `filters` keeps, oldest first.
#[must_use]
pub fn matches(events: &[Event], filters: &Filters) -> Vec<MatchResult> {
    let mut out: Vec<MatchResult> = events
        .iter()
        .filter(|ev| filters.matches(ev))
        .flat_map(|ev| ev.rounds.iter().map(move |r| (ev, r)))
        .filter(|(_, r)| r.kind != Kind::Bye)
        .filter_map(|(ev, r)| {
            Some(MatchResult {
                own_leader: ev.leader.as_ref().map(|l| l.code.clone()),
                opponent: r.opponent.clone(),
                opponent_name: r.opponent_name.clone(),
                opponent_member: r.opponent_member.clone(),
                result: r.result()?,
                event_id: ev.id,
                order: (ev.date.clone(), ev.id, r.round_no),
            })
        })
        .collect();
    out.sort_by(|a, b| a.order.cmp(&b.order));
    out
}

/// Every decided game of the events `filters` keeps, oldest first.
#[must_use]
pub fn games(events: &[Event], filters: &Filters) -> Vec<GamePlayed> {
    let mut out: Vec<GamePlayed> = events
        .iter()
        .filter(|ev| filters.matches(ev))
        .flat_map(|ev| ev.rounds.iter().map(move |r| (ev, r)))
        .flat_map(|(ev, r)| r.played().map(move |g| (ev, r, g)))
        .filter_map(|(ev, r, g)| {
            Some(GamePlayed {
                opponent: r.opponent.clone(),
                result: g.result?,
                went_first: g.went_first,
                chose_turn: r.chose_turn(g.game_no),
                die_decided: r.die_decided(g.game_no),
                order: (ev.date.clone(), ev.id, r.round_no, g.game_no),
            })
        })
        .collect();
    out.sort_by(|a, b| a.order.cmp(&b.order));
    out
}
