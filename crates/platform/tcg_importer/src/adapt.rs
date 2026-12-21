/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 15:07:09.451702
+ Revised: 	2026/12/21 15:24:53.553448
*/

//! The client's answers as the mapping reads them: each TCG+ type becomes the mapping's plain value.

use timtapper_tcg_import::{Games, Stages, TcgOpponent, TcgRound, TcgRow};
use timtapper_tcg_plus::{EventRules, HistoryRound, Opponent, Standing};

/// Who a round was against.
pub(crate) fn opponent_of(opponent: &Opponent) -> TcgOpponent {
    match opponent {
        Opponent::Player(player) => TcgOpponent::Player {
            name: player.name.clone(),
            member: player.member.clone(),
        },
        Opponent::Bye => TcgOpponent::Bye,
        Opponent::Loss => TcgOpponent::Loss,
        Opponent::Unknown => TcgOpponent::Unknown,
    }
}

/// One of the player's rounds (a Swiss round has one opponent; none shown is hidden data).
pub(crate) fn round_of(round: &HistoryRound) -> TcgRound {
    TcgRound {
        round_no: round.round_no,
        table: round.table.clone(),
        opponent: round.opponents.first().map_or(TcgOpponent::Unknown, opponent_of),
        won: round.won,
        wins: round.wins,
        losses: round.losses,
        draws: round.draws,
    }
}

/// The games and the stages the event's rules give.
pub(crate) fn rules_of(rules: EventRules) -> (Games, Stages) {
    let games = if rules.is_best_of_one { Games::One } else { Games::Three };
    let stages = match (rules.only_swiss, rules.only_bracket_single) {
        (true, _) => Stages::SwissOnly,
        (false, true) => Stages::BracketOnly,
        (false, false) => Stages::SwissThenCut,
    };
    (games, stages)
}

/// One standings row: its first player's name and number when the row has no name of its own.
pub(crate) fn row_of(standing: &Standing) -> TcgRow {
    let player = standing.players.first();
    TcgRow {
        rank: standing.rank,
        name: standing
            .display_name
            .clone()
            .or_else(|| player.and_then(|p| p.name.clone())),
        member: player.and_then(|p| p.member.clone()),
        wins: standing.wins.unwrap_or(0),
        losses: standing.losses.unwrap_or(0),
        draws: standing.draws.unwrap_or(0),
        points: standing.match_point.unwrap_or(0),
        omw: standing.omw,
        ogw: standing.ogw,
        oomw: standing.oomw,
        is_self: standing.is_own_team,
    }
}
