/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:49:41.716838
+ Revised: 	2026/12/21 13:49:41.716838
*/

//! The player's rounds in an event (`event/{event}/history`): each round's table, opponents, result and counts.

use serde::Deserialize;

use super::{
    fields::{count, or_default, text_or_number},
    player::{Opponent, PlayerAnswer},
};

/// One of the player's rounds in an event.
#[derive(Debug, Clone, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "one field per flag TCG+ sends for a round; they are read one by one, not as a set"
)]
pub struct HistoryRound {
    /// The round's number.
    pub round_no: Option<u32>,
    /// The table, as TCG+ names it.
    pub table: Option<String>,
    /// Who it was against: one opponent in a Swiss round, a bye, or none when TCG+ shows none.
    pub opponents: Vec<Opponent>,
    /// Whether the player won it; `None` while it has no result (a bye counts as a win).
    pub won: Option<bool>,
    /// Games won in the round.
    pub wins: u32,
    /// Games lost in the round.
    pub losses: u32,
    /// Games drawn in the round.
    pub draws: u32,
    /// The match points the round gave.
    pub match_point: Option<u32>,
    /// Both players won (TCG+'s `is_both_win`).
    pub both_win: bool,
    /// Both players lost (TCG+'s `is_both_lose`).
    pub both_lose: bool,
    /// The win came by ascendance (TCG+'s `is_win_ascendance`).
    pub win_ascendance: bool,
    /// TCG+ hides this round's data from the player.
    pub user_data_hidden: bool,
}

/// What a history answer holds: its rounds, and whether the event is a battle royale (which this client doesn't
/// read).
pub(crate) struct History {
    pub(crate) battle_royale: bool,
    pub(crate) rounds: Vec<HistoryRound>,
}

#[derive(Deserialize)]
struct HistoryAnswer {
    #[serde(default, deserialize_with = "or_default")]
    event: EventFlags,
    #[serde(default, deserialize_with = "or_default")]
    rounds: Vec<RoundAnswer>,
}

#[derive(Default, Deserialize)]
struct EventFlags {
    #[serde(default, deserialize_with = "or_default")]
    is_battle_royale: bool,
}

#[derive(Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "one field per flag TCG+ sends for a round; they are read one by one, not as a set"
)]
struct RoundAnswer {
    #[serde(default, deserialize_with = "count")]
    round_no: Option<u32>,
    #[serde(default, deserialize_with = "text_or_number")]
    table_no: Option<String>,
    #[serde(default, deserialize_with = "or_default")]
    opponent_users: Vec<PlayerAnswer>,
    #[serde(default, deserialize_with = "or_default")]
    is_win: Option<bool>,
    #[serde(default, deserialize_with = "or_default")]
    is_by_win: bool,
    #[serde(default, deserialize_with = "count")]
    win_count: Option<u32>,
    #[serde(default, deserialize_with = "count")]
    lose_count: Option<u32>,
    #[serde(default, deserialize_with = "count")]
    draw_count: Option<u32>,
    #[serde(default, deserialize_with = "count")]
    match_point: Option<u32>,
    #[serde(default, deserialize_with = "or_default")]
    is_both_win: bool,
    #[serde(default, deserialize_with = "or_default")]
    is_both_lose: bool,
    #[serde(default, deserialize_with = "or_default")]
    is_win_ascendance: bool,
    #[serde(default, deserialize_with = "or_default")]
    is_user_data_hidden: bool,
}

impl History {
    pub(crate) fn from_answer(value: serde_json::Value) -> Result<Self, serde_json::Error> {
        let answer: HistoryAnswer = serde_json::from_value(value)?;
        Ok(Self {
            battle_royale: answer.event.is_battle_royale,
            rounds: answer.rounds.into_iter().map(HistoryRound::from_round).collect(),
        })
    }
}

impl HistoryRound {
    fn from_round(round: RoundAnswer) -> Self {
        let mut opponents: Vec<Opponent> = round.opponent_users.iter().map(PlayerAnswer::opponent).collect();
        if round.is_by_win && opponents.is_empty() {
            opponents.push(Opponent::Bye);
        }
        Self {
            round_no: round.round_no,
            table: round.table_no,
            opponents,
            won: if round.is_by_win { Some(true) } else { round.is_win },
            wins: round.win_count.unwrap_or(0),
            losses: round.lose_count.unwrap_or(0),
            draws: round.draw_count.unwrap_or(0),
            match_point: round.match_point,
            both_win: round.is_both_win,
            both_lose: round.is_both_lose,
            win_ascendance: round.is_win_ascendance,
            user_data_hidden: round.is_user_data_hidden,
        }
    }
}
