/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:49:42.148303
+ Revised: 	2026/12/21 13:49:42.148303
*/

//! The player's profile (`profile`).

use serde::Deserialize;

use super::fields::{int, text_or_number};

/// The signed-in player's profile.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Profile {
    /// The player's name on TCG+.
    #[serde(default)]
    pub player_name: Option<String>,
    /// The member number, as written (leading zeros included).
    #[serde(default, deserialize_with = "text_or_number")]
    pub membership_number: Option<String>,
    /// TCG+'s id of the player's country.
    #[serde(default, deserialize_with = "int")]
    pub country_id: Option<i64>,
    /// The player's game title as TCG+ sends it (its shape is not read yet).
    #[serde(default)]
    pub user_game_title: Option<serde_json::Value>,
}

impl Profile {
    pub(crate) fn from_answer(value: serde_json::Value) -> Result<Self, serde_json::Error> {
        serde_json::from_value(value)
    }
}
