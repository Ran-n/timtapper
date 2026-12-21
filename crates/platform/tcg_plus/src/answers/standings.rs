/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:49:42.338897
+ Revised: 	2026/12/21 13:49:42.338897
*/

//! The standings of an event (`event/{event}/standing`): every row, the rules the event was played under, and the
//! round count. TCG+ gives only the latest table, so a table per round is saved while the event runs.

use serde::Deserialize;

use super::{
    fields::{count, or_default, percent, text_or_number},
    player::{Player, PlayerAnswer},
};

/// The standings table of an event.
#[derive(Debug, Clone, PartialEq)]
pub struct Standings {
    /// The rounds played so far, as TCG+ counts them.
    pub round_no: Option<u32>,
    /// The rules the event was played under.
    pub rules: EventRules,
    /// Every row, in TCG+'s order.
    pub rows: Vec<Standing>,
}

/// The rules flags TCG+ sends beside the standings: in the live answer they sit next to `event` (seen on 2026-12-21),
/// and a flag sent inside `event` is read too.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "one field per flag TCG+ sends; they are read one by one, not as a set"
)]
pub struct EventRules {
    /// Every match is one game.
    #[serde(default, deserialize_with = "or_default")]
    pub is_best_of_one: bool,
    /// Swiss rounds only, no top cut.
    #[serde(default, deserialize_with = "or_default")]
    pub only_swiss: bool,
    /// A single-elimination bracket only.
    #[serde(default, deserialize_with = "or_default")]
    pub only_bracket_single: bool,
    /// A battle royale (not read by this client).
    #[serde(default, deserialize_with = "or_default")]
    pub is_battle_royale: bool,
    /// The standings show percentages.
    #[serde(default, deserialize_with = "or_default")]
    pub use_percentage: bool,
}

/// One row of the standings.
#[derive(Debug, Clone, PartialEq)]
pub struct Standing {
    /// The place.
    pub rank: Option<u32>,
    /// The player's name as TCG+ shows it (a hidden row shows none).
    pub display_name: Option<String>,
    /// Matches won.
    pub wins: Option<u32>,
    /// Matches lost.
    pub losses: Option<u32>,
    /// Matches drawn.
    pub draws: Option<u32>,
    /// The match points.
    pub match_point: Option<u32>,
    /// Game win rate, as a fraction (0.583 for "58.3%").
    pub game_win: Option<f64>,
    /// Opponents' match win rate (OMW), as a fraction.
    pub omw: Option<f64>,
    /// Opponents' game win rate (OGW), as a fraction.
    pub ogw: Option<f64>,
    /// Opponents' OMW (OOMW), as a fraction.
    pub oomw: Option<f64>,
    /// The players in the row (a team has several), with their member numbers.
    pub players: Vec<Player>,
    /// The row is the player's own team.
    pub is_own_team: bool,
    /// How many players the row holds.
    pub users_count: Option<u32>,
    /// TCG+ hides this row's data from the player.
    pub is_user_data_hidden: bool,
}

impl EventRules {
    /// The flags set in either place TCG+ may send them.
    fn either(self, other: Self) -> Self {
        Self {
            is_best_of_one: self.is_best_of_one || other.is_best_of_one,
            only_swiss: self.only_swiss || other.only_swiss,
            only_bracket_single: self.only_bracket_single || other.only_bracket_single,
            is_battle_royale: self.is_battle_royale || other.is_battle_royale,
            use_percentage: self.use_percentage || other.use_percentage,
        }
    }
}

#[derive(Deserialize)]
struct StandingsAnswer {
    #[serde(default)]
    event: Option<StandingsEvent>,
    #[serde(flatten)]
    rules: EventRules,
}

#[derive(Deserialize)]
struct StandingsEvent {
    #[serde(default, deserialize_with = "count")]
    round_no: Option<u32>,
    #[serde(flatten)]
    rules: EventRules,
    #[serde(default, deserialize_with = "or_default")]
    rankings: Vec<RowAnswer>,
}

#[derive(Deserialize)]
struct RowAnswer {
    #[serde(default, deserialize_with = "count")]
    rank: Option<u32>,
    #[serde(default, deserialize_with = "text_or_number")]
    display_name: Option<String>,
    #[serde(default, deserialize_with = "count")]
    win_count: Option<u32>,
    #[serde(default, deserialize_with = "count")]
    lose_count: Option<u32>,
    #[serde(default, deserialize_with = "count")]
    draw_count: Option<u32>,
    #[serde(default, deserialize_with = "count")]
    match_point: Option<u32>,
    #[serde(default, deserialize_with = "percent")]
    game_win_percentage: Option<f64>,
    #[serde(default, deserialize_with = "percent")]
    opp_match_win_percentage: Option<f64>,
    #[serde(default, deserialize_with = "percent")]
    opp_game_win_percentage: Option<f64>,
    #[serde(default, deserialize_with = "percent")]
    opp_opp_match_win_percentage: Option<f64>,
    #[serde(default, deserialize_with = "or_default")]
    users: Vec<PlayerAnswer>,
    #[serde(default, deserialize_with = "or_default")]
    is_own_team: bool,
    #[serde(default, deserialize_with = "count")]
    users_count: Option<u32>,
    #[serde(default, deserialize_with = "or_default")]
    is_user_data_hidden: bool,
}

impl Standings {
    pub(crate) fn from_answer(value: serde_json::Value) -> Result<Self, serde_json::Error> {
        let answer: StandingsAnswer = serde_json::from_value(value)?;
        Ok(match answer.event {
            Some(event) => Self {
                round_no: event.round_no,
                rules: answer.rules.either(event.rules),
                rows: event.rankings.into_iter().map(Standing::from_row).collect(),
            },
            None => Self {
                round_no: None,
                rules: answer.rules,
                rows: Vec::new(),
            },
        })
    }
}

impl Standing {
    fn from_row(row: RowAnswer) -> Self {
        Self {
            rank: row.rank,
            display_name: row.display_name,
            wins: row.win_count,
            losses: row.lose_count,
            draws: row.draw_count,
            match_point: row.match_point,
            game_win: row.game_win_percentage,
            omw: row.opp_match_win_percentage,
            ogw: row.opp_game_win_percentage,
            oomw: row.opp_opp_match_win_percentage,
            players: row.users.iter().map(PlayerAnswer::player).collect(),
            is_own_team: row.is_own_team,
            users_count: row.users_count,
            is_user_data_hidden: row.is_user_data_hidden,
        }
    }
}
