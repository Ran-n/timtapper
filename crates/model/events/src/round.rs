/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:35:24.811293
+ Revised: 	2026/12/21 14:27:53.400321
*/

//! A round: a best of 1 or 3 won by whoever first wins most of its games, or a bye won without games. Ported
//! from `events/domain.py`.

use std::collections::BTreeSet;

use crate::{Game, GameResult, LeaderRef, RoundField, Source};

/// What kind of round it was.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A Swiss round: game 1's turn order is chosen by the die winner.
    Swiss,
    /// A top-cut round: game 1's turn order is chosen by the higher seed.
    TopCut,
    /// No opponent and no games; counts as a win.
    Bye,
}

impl Kind {
    /// The stored key (`match.kind`).
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::Swiss => "swiss",
            Self::TopCut => "top_cut",
            Self::Bye => "bye",
        }
    }

    /// The kind a stored key stands for; `None` for an unknown key.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        match key {
            "swiss" => Some(Self::Swiss),
            "top_cut" => Some(Self::TopCut),
            "bye" => Some(Self::Bye),
            _ => None,
        }
    }

    /// Top-cut rounds are played as best of 3 by default, Swiss as best of 1.
    #[must_use]
    pub fn default_best_of(self) -> u8 {
        if self == Self::TopCut { 3 } else { 1 }
    }
}

/// A round: Swiss or top cut against one opponent, played as a best of 1 or 3, or a bye.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Round {
    /// The round's number in its event, from 1.
    pub round_no: u32,
    /// Swiss, top cut or bye.
    pub kind: Kind,
    /// The opponent's leader; `None` for a bye, and for a played round whose leader isn't picked yet ("leader to
    /// fill", which only a gathered round can have). A bye is told by its kind, never by this being `None`.
    pub opponent: Option<LeaderRef>,
    /// 1 or 3.
    pub best_of: u8,
    /// Free text.
    pub notes: String,
    /// The games stored for it, in order.
    pub games: Vec<Game>,
    /// Typed by hand, or gathered from Bandai TCG+.
    pub source: Source,
    /// The table the round was played at, as TCG+ gives it.
    pub table_no: Option<String>,
    /// The opponent's name, as TCG+ gives it (personal data: never logged).
    pub opponent_name: Option<String>,
    /// The opponent's membership number, as TCG+ gives it (personal data: never logged).
    pub opponent_member: Option<String>,
    /// The fields the person changed by hand after the round came from TCG+; a refresh never writes them. Always
    /// empty for a manual round.
    pub user_set: BTreeSet<RoundField>,
}

impl Round {
    /// How many games win the round: 1 of 1, 2 of 3.
    #[must_use]
    pub fn to_win(&self) -> usize {
        usize::from(self.best_of / 2 + 1)
    }

    /// Games won.
    #[must_use]
    pub fn wins(&self) -> usize {
        self.count(GameResult::Win)
    }

    /// Games lost.
    #[must_use]
    pub fn losses(&self) -> usize {
        self.count(GameResult::Loss)
    }

    fn count(&self, result: GameResult) -> usize {
        self.games.iter().filter(|g| g.result == Some(result)).count()
    }

    /// Won once enough games are won (a bye always), lost once enough are lost, `None` while being played.
    #[must_use]
    pub fn result(&self) -> Option<GameResult> {
        if self.kind == Kind::Bye || self.wins() >= self.to_win() {
            Some(GameResult::Win)
        } else if self.losses() >= self.to_win() {
            Some(GameResult::Loss)
        } else {
            None
        }
    }

    /// Game `game_no`, or an empty one when it isn't stored (not played).
    #[must_use]
    pub fn game(&self, game_no: u8) -> Game {
        self.games
            .iter()
            .find(|g| g.game_no == game_no)
            .copied()
            .unwrap_or(Game {
                game_no,
                ..Game::default()
            })
    }

    /// Whether you chose the turn order in `game_no`: as noted, else by the rules (the previous game's loser chose).
    #[must_use]
    pub fn chose_turn(&self, game_no: u8) -> Option<bool> {
        self.game(game_no).chose_turn.or_else(|| self.rule_chose_turn(game_no))
    }

    /// Whether you chose the turn order in `game_no` by the rules alone (the previous game's loser chose), whatever is
    /// noted: `None` for game 1, or when the previous game has no result.
    #[must_use]
    pub fn rule_chose_turn(&self, game_no: u8) -> Option<bool> {
        if game_no <= 1 {
            return None;
        }
        self.game(game_no - 1).result.map(|r| r == GameResult::Loss)
    }

    /// Whether `game_no`'s chooser comes from the rules, not a note: a later game, not overridden.
    #[must_use]
    pub fn chose_by_rule(&self, game_no: u8) -> bool {
        game_no > 1 && self.game(game_no).chose_turn.is_none()
    }

    /// Whether the die decided who chose: game 1 of a Swiss round (top cut goes by seed, later games by the
    /// result before).
    #[must_use]
    pub fn die_decided(&self, game_no: u8) -> bool {
        game_no == 1 && self.kind == Kind::Swiss
    }

    /// Whether a game after `game_no` holds something noted: what cutting the round to `game_no` games would lose.
    #[must_use]
    pub fn noted_beyond(&self, game_no: u8) -> bool {
        self.games.iter().any(|g| g.game_no > game_no && g.noted())
    }

    /// The games that have a result, in order.
    pub fn played(&self) -> impl Iterator<Item = &Game> {
        self.games.iter().filter(|g| g.result.is_some())
    }
}
