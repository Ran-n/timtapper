/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:49:41.929863
+ Revised: 	2026/12/21 13:49:41.929863
*/

//! A player as TCG+ names them, and who a round was against: a player, a bye or an automatic loss.

use serde::Deserialize;

use super::fields::text_or_number;

/// How TCG+ marks a bye or an automatic loss in place of an opponent's name.
const BYE: &str = "BYE@@@";
const LOSS: &str = "LOSS@@@";

/// A player: their name and member number as TCG+ shows them. Either may be missing (a hidden player shows neither).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Player {
    /// The name TCG+ shows.
    pub name: Option<String>,
    /// The member number, as written (leading zeros included).
    pub member: Option<String>,
}

/// Who a round was against.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Opponent {
    /// A player, by the name and member number TCG+ shows.
    Player(Player),
    /// A bye.
    Bye,
    /// An automatic loss (TCG+'s `LOSS@@@`).
    Loss,
    /// Not shown at all.
    Unknown,
}

impl Opponent {
    /// The opponent TCG+ names `name` (`BYE@@@…`, `LOSS@@@…` or a player's name), with no member number.
    #[must_use]
    pub fn from_name(name: Option<&str>) -> Self {
        Self::from_player(name, None)
    }

    /// The opponent with `name` and `member` (either may be missing): a bye or a loss by its name marker, a player
    /// otherwise, and [`Opponent::Unknown`] when TCG+ shows neither.
    #[must_use]
    pub fn from_player(name: Option<&str>, member: Option<&str>) -> Self {
        let name = name.map(str::trim).filter(|name| !name.is_empty());
        let member = member.map(str::trim).filter(|member| !member.is_empty());
        match (name, member) {
            (Some(name), _) if name.starts_with(BYE) => Self::Bye,
            (Some(name), _) if name.starts_with(LOSS) => Self::Loss,
            (None, None) => Self::Unknown,
            (name, member) => Self::Player(Player {
                name: name.map(str::to_owned),
                member: member.map(str::to_owned),
            }),
        }
    }
}

/// A player as a standings row, a history round or a result names them.
#[derive(Deserialize)]
pub(crate) struct PlayerAnswer {
    #[serde(default)]
    player_name: Option<String>,
    #[serde(default, deserialize_with = "text_or_number")]
    membership_number: Option<String>,
}

impl PlayerAnswer {
    /// The opponent this player is, for a round.
    pub(crate) fn opponent(&self) -> Opponent {
        Opponent::from_player(self.player_name.as_deref(), self.membership_number.as_deref())
    }

    /// The player this is.
    pub(crate) fn player(&self) -> Player {
        Player {
            name: self.player_name.clone(),
            member: self.membership_number.clone(),
        }
    }
}
