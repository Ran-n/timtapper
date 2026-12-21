/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 15:01:12.328330
+ Revised: 	2026/12/21 15:24:53.494262
*/

//! A standings table as timtapper keeps it: one row per player in TCG+'s order, the own row flagged, the rates as
//! percentages with one decimal (TCG+ gives fractions).

use timtapper_events::StandingRow;

use crate::input::TcgRow;

/// A fraction as a percentage with one decimal (0.583 → 58.3).
fn percent(fraction: Option<f64>) -> Option<f64> {
    fraction.map(|f| (f * 1000.0).round() / 10.0)
}

/// The rows as stored: position from 1 in TCG+'s order, a rank from TCG+ (or the position when it gives none or 0),
/// and a hidden name as an empty text.
#[must_use]
pub fn standings_of(rows: &[TcgRow]) -> Vec<StandingRow> {
    rows.iter()
        .zip(1u32..)
        .map(|(row, position)| StandingRow {
            position,
            rank: row.rank.filter(|rank| *rank >= 1).unwrap_or(position),
            player_name: row.name.clone().unwrap_or_default(),
            member: row.member.clone(),
            wins: row.wins,
            losses: row.losses,
            draws: row.draws,
            points: row.points,
            omw: percent(row.omw),
            ogw: percent(row.ogw),
            oomw: percent(row.oomw),
            is_self: row.is_self,
        })
        .collect()
}
