/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:49:42.244213
+ Revised: 	2026/12/21 13:49:42.244213
*/

//! The final placings of an event (`ranking/event_result/{event}`).

use serde::Deserialize;

use super::fields::{int, or_default, text_or_number};

/// One place of the final results: the rank and the players there (a team has several).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placing {
    /// The place.
    pub rank: Option<u32>,
    /// The players in it.
    pub players: Vec<ResultPlayer>,
}

/// A player of a final result.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ResultPlayer {
    /// TCG+'s id of the player.
    #[serde(default, deserialize_with = "int")]
    pub id: Option<i64>,
    /// The name TCG+ shows.
    #[serde(default)]
    pub player_name: Option<String>,
    /// The player's public id on TCG+.
    #[serde(default, deserialize_with = "text_or_number")]
    pub public_id: Option<String>,
}

#[derive(Deserialize)]
struct ResultsAnswer {
    #[serde(default, deserialize_with = "or_default")]
    rankings: Vec<PlacingAnswer>,
}

#[derive(Deserialize)]
struct PlacingAnswer {
    #[serde(default, deserialize_with = "super::fields::count")]
    rank: Option<u32>,
    #[serde(default, deserialize_with = "or_default")]
    users: Vec<ResultPlayer>,
}

impl Placing {
    pub(crate) fn from_answer(value: serde_json::Value) -> Result<Vec<Self>, serde_json::Error> {
        let answer: ResultsAnswer = serde_json::from_value(value)?;
        Ok(answer
            .rankings
            .into_iter()
            .map(|placing| Self {
                rank: placing.rank,
                players: placing.users,
            })
            .collect())
    }
}
