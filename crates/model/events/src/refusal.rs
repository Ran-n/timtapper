/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:39:04.693701
+ Revised: 	2026/12/25 00:04:27.370164
*/

//! Why a change to an event, round or game was turned down. The texts are the Python app's `EventError` sentences
//! (`events/repository.py`), so both apps say the same; the UI translates them by variant.

/// A change the rules or the catalogue don't allow; nothing was changed.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Refusal {
    /// The name is blank.
    #[error("event name is required")]
    NameRequired,
    /// The name is longer than [`crate::EVENT_NAME_MAX`] characters.
    #[error("event name is longer than {max} characters", max = crate::EVENT_NAME_MAX)]
    NameTooLong,
    /// The opponent's name is longer than [`crate::OPPONENT_NAME_MAX`] characters.
    #[error("opponent's name is longer than {max} characters", max = crate::OPPONENT_NAME_MAX)]
    OpponentNameTooLong,
    /// The store is longer than [`crate::STORE_MAX`] characters.
    #[error("store is longer than {max} characters", max = crate::STORE_MAX)]
    StoreTooLong,
    /// The date isn't `YYYY-MM-DD`.
    #[error("date must be a date")]
    InvalidDate,
    /// A placement outside 1 to [`crate::COUNT_MAX`].
    #[error("placement must be a whole number from 1 to {max}", max = crate::COUNT_MAX)]
    InvalidPlacement,
    /// A player count outside 1 to [`crate::COUNT_MAX`].
    #[error("players must be a whole number from 1 to {max}", max = crate::COUNT_MAX)]
    InvalidPlayers,
    /// The placement is past the number of players.
    #[error("placement {placement} is past the {players} players")]
    PlacementPastPlayers {
        /// The placement asked for.
        placement: u32,
        /// The players there were.
        players: u32,
    },
    /// No leader has this card code.
    #[error("unknown leader {0:?}")]
    UnknownLeader(String),
    /// No set has this code.
    #[error("unknown set {0:?}")]
    UnknownSet(String),
    /// The event already has [`crate::ROUNDS_MAX`] rounds: the app adds no more (an older database may hold more;
    /// its backup still restores).
    #[error("an event has at most {max} rounds", max = crate::ROUNDS_MAX)]
    TooManyRounds,
    /// A round's best-of other than 1 or 3.
    #[error("best_of must be 1 or 3")]
    InvalidBestOf,
    /// A bye was given an opponent.
    #[error("a bye has no opponent")]
    ByeHasNoOpponent,
    /// The change drops games that hold a result or a turn order, and wasn't confirmed to drop them.
    #[error("the change drops games that hold a result or a turn order")]
    NotedGamesWouldBeDropped,
    /// A played round without an opponent.
    #[error("a played round needs an opponent")]
    OpponentRequired,
    /// A game was changed on a bye.
    #[error("a bye has no games")]
    ByeHasNoGames,
    /// A game number outside the round's best-of.
    #[error("game {game_no} is not part of a best of {best_of}")]
    NoSuchGame {
        /// The game asked for.
        game_no: u8,
        /// The round's best-of.
        best_of: u8,
    },
    /// No event has this id.
    #[error("event {0} not found")]
    EventNotFound(i64),
    /// An event gathered from TCG+ is already stored under this TCG+ id: a refresh merges into it.
    #[error("event {0} from Bandai TCG+ is already stored")]
    AlreadyImported(i64),
    /// A refresh from TCG+ was asked for an event typed in by hand: nothing from TCG+ may overwrite it.
    #[error("event {0} was not gathered from Bandai TCG+")]
    NotFromTcgPlus(i64),
    /// The event has no round with this number.
    #[error("round {round_no} of event {event_id} not found")]
    RoundNotFound {
        /// The event.
        event_id: i64,
        /// The round number asked for.
        round_no: u32,
    },
}
