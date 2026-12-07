/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:35:24.692933
+ Revised: 	2026/12/05 21:44:37.349168
*/

//! A game and its result. The OPTCG has no draws: a drawn game is a loss for both players.

/// One game's result: there are no draws in the OPTCG.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameResult {
    /// You won the game.
    Win,
    /// You lost the game (a draw counts as a loss for both players).
    Loss,
}

impl GameResult {
    /// The stored letter, as the Python app's database and backups hold it.
    #[must_use]
    pub fn letter(self) -> &'static str {
        match self {
            Self::Win => "W",
            Self::Loss => "L",
        }
    }

    /// The result a stored letter stands for; `None` for anything else.
    #[must_use]
    pub fn from_letter(letter: &str) -> Option<Self> {
        match letter {
            "W" => Some(Self::Win),
            "L" => Some(Self::Loss),
            _ => None,
        }
    }
}

/// One game of a round. Every field is optional: `None` means not played yet, or not noted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Game {
    /// 1 to 3.
    pub game_no: u8,
    /// The result, once played.
    pub result: Option<GameResult>,
    /// Whether you went first.
    pub went_first: Option<bool>,
    /// Whether you chose the turn order. Game 1: as noted. Later games: `None` follows the rules (the previous
    /// game's loser chose); a value overrides them.
    pub chose_turn: Option<bool>,
}

impl Game {
    /// Something was noted about this game: its result, turn order or who chose it.
    #[must_use]
    pub fn noted(&self) -> bool {
        self.result.is_some() || self.went_first.is_some() || self.chose_turn.is_some()
    }
}
