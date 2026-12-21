/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:27:40.364531
+ Revised: 	2026/12/21 14:27:40.364531
*/

//! One row of a standings table as Bandai TCG+ shows it after a round: the whole field, not just the player.

/// One player's row in a round's standings. TCG+ gives only the latest table, so each round's table is saved as it
/// comes (see `SharedStore`'s `replace_standings`).
///
/// A row is keyed by its `position` (its place in the table as TCG+ lists it), not its `rank`: two players can share
/// a rank, and a membership number may be hidden, so nothing else in the row is a key.
#[derive(Debug, Clone, PartialEq)]
pub struct StandingRow {
    /// The row's place in the table as listed, from 1: the key with the event and round.
    pub position: u32,
    /// The rank TCG+ shows, from 1; rows may share one.
    pub rank: u32,
    /// The player's name as TCG+ shows it.
    pub player_name: String,
    /// The membership number, when TCG+ shows it.
    pub member: Option<String>,
    /// Rounds won.
    pub wins: u32,
    /// Rounds lost.
    pub losses: u32,
    /// Rounds drawn (a draw is no result in the OPTCG, but TCG+ counts it).
    pub draws: u32,
    /// Match points.
    pub points: u32,
    /// Opponents' match-win rate, in percent (each opponent floored at 33 %, as TCG+ computes it).
    pub omw: Option<f64>,
    /// Game-win rate, in percent.
    pub ogw: Option<f64>,
    /// Opponents' opponents' match-win rate, in percent.
    pub oomw: Option<f64>,
    /// Whether this row is the person's own.
    pub is_self: bool,
}
