/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 15:01:11.644878
+ Revised: 	2026/12/23 03:08:14.601384
*/

//! The answers the mapping reads, as plain values: the platform importer turns Bandai TCG+'s answers into these, so
//! this crate depends on no client. Percentages are fractions (0.583 for "58.3%"), as TCG+ gives them.

/// How many games a match is: TCG+'s `is_best_of_one` flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Games {
    /// Every match is one game.
    One,
    /// Matches are best of three (a top cut, or a Swiss round in a best-of-three event).
    Three,
}

/// Which stages the event has (TCG+'s `only_swiss` and `only_bracket_single` flags).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stages {
    /// Swiss rounds only.
    SwissOnly,
    /// A single-elimination bracket only.
    BracketOnly,
    /// Swiss rounds, then a top cut.
    SwissThenCut,
}

/// Whether the event has finished (its final results exist) or is still running.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Its final results are out.
    Finished,
    /// Still being played, or not known to be over.
    Running,
}

/// Who a round was against, as TCG+ names them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TcgOpponent {
    /// A player; either part may be hidden.
    Player {
        /// The name TCG+ shows.
        name: Option<String>,
        /// The membership number TCG+ shows.
        member: Option<String>,
    },
    /// A bye (TCG+'s `BYE@@@`, or a bye flagged by TCG+).
    Bye,
    /// An automatic loss with no opponent shown (TCG+'s `LOSS@@@`).
    Loss,
    /// Nothing shown (hidden data).
    Unknown,
}

/// One of the player's rounds in an event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TcgRound {
    /// The round's number; `None` when TCG+ gives none.
    pub round_no: Option<u32>,
    /// The table, as TCG+ names it.
    pub table: Option<String>,
    /// Who it was against.
    pub opponent: TcgOpponent,
    /// Whether the player won; `None` while it has no result (hidden or still being played).
    pub won: Option<bool>,
    /// Games won.
    pub wins: u32,
    /// Games lost.
    pub losses: u32,
    /// Games drawn (counted as losses: timtapper has no draws).
    pub draws: u32,
}

/// One row of a standings table.
#[derive(Debug, Clone, PartialEq)]
pub struct TcgRow {
    /// The rank TCG+ shows.
    pub rank: Option<u32>,
    /// The name TCG+ shows; `None` when hidden.
    pub name: Option<String>,
    /// The membership number, when shown.
    pub member: Option<String>,
    /// Matches won.
    pub wins: u32,
    /// Matches lost.
    pub losses: u32,
    /// Matches drawn.
    pub draws: u32,
    /// Match points.
    pub points: u32,
    /// Opponents' match-win rate, as a fraction.
    pub omw: Option<f64>,
    /// Opponents' game-win rate, as a fraction.
    pub ogw: Option<f64>,
    /// Opponents' OMW, as a fraction.
    pub oomw: Option<f64>,
    /// The row is the player's own.
    pub is_self: bool,
}

/// Everything TCG+ answers about one event of the player's.
#[derive(Debug, Clone, PartialEq)]
pub struct TcgEvent {
    /// TCG+'s id of the event.
    pub id: i64,
    /// When the answers were gathered, `YYYY-MM-DD HH:MM:SS` (UTC).
    pub refreshed_at: String,
    /// The series title (its name on TCG+), when given.
    pub series_title: Option<String>,
    /// The store or organiser, when given.
    pub organizer: Option<String>,
    /// The store's place, when TCG+ gives one.
    pub place: Option<timtapper_events::Place>,
    /// The start as TCG+ writes it (its date is read as the event's local day).
    pub start: Option<String>,
    /// How many players applied (used when the standings aren't read).
    pub applicants: Option<u32>,
    /// Best of one or three, from the standings' rules; `None` when the standings weren't read (then inferred).
    pub games: Option<Games>,
    /// The stages, from the standings' rules (Swiss-only when they weren't read).
    pub stages: Stages,
    /// The Swiss rounds, from the standings' round count; `None` when it isn't known.
    pub swiss_rounds: Option<u32>,
    /// Finished or running.
    pub outcome: Outcome,
    /// The player's own rounds.
    pub rounds: Vec<TcgRound>,
    /// The standings table, in TCG+'s order (empty when not read).
    pub standings: Vec<TcgRow>,
    /// The leader card number of the player's registered deck, when there is one.
    pub leader: Option<String>,
}
