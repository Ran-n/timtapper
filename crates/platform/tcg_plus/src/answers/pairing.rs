/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:49:41.812423
+ Revised: 	2026/12/21 13:49:41.812423
*/

//! The round being played (`pairing/{event}`): the live pairing, read while the event runs.

use serde::Deserialize;

use super::{
    fields::{or_default, text_or_number},
    player::Opponent,
};

/// The round being played.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pairing {
    /// The round's number.
    pub round_no: Option<u32>,
    /// The table, as TCG+ names it (a number or a label).
    pub table: Option<String>,
    /// Who the player faces: a name, or a bye or loss TCG+ gave.
    pub opponent: Opponent,
    /// Whether a result is in.
    pub has_result: bool,
    /// Games won and lost in this match, once reported.
    pub games: Option<(u32, u32)>,
}

#[derive(Deserialize)]
struct PairingAnswer {
    #[serde(default, deserialize_with = "or_default")]
    r#match: PairingMatch,
    #[serde(default)]
    opponent_name: Option<String>,
    #[serde(default)]
    your_win_count: Option<u32>,
    #[serde(default)]
    opponent_win_count: Option<u32>,
}

#[derive(Default, Deserialize)]
struct PairingMatch {
    #[serde(default)]
    round_no: Option<u32>,
    #[serde(default, deserialize_with = "text_or_number")]
    table_no: Option<String>,
    #[serde(default, deserialize_with = "or_default")]
    has_result: bool,
}

impl Pairing {
    pub(crate) fn from_answer(value: serde_json::Value) -> Result<Self, serde_json::Error> {
        let answer: PairingAnswer = serde_json::from_value(value)?;
        Ok(Self {
            round_no: answer.r#match.round_no,
            table: answer.r#match.table_no,
            opponent: Opponent::from_name(answer.opponent_name.as_deref()),
            has_result: answer.r#match.has_result,
            games: answer.your_win_count.zip(answer.opponent_win_count),
        })
    }
}
