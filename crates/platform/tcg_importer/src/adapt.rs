/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 15:07:09.451702
+ Revised: 	2026/12/22 17:02:10.472859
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

/// A text without its blanks, or none when it is blank (TCG+ sends an empty name for a one-player row).
fn non_blank(text: Option<&str>) -> Option<String> {
    text.map(str::trim).filter(|text| !text.is_empty()).map(str::to_owned)
}

/// The name a standings row shows: the row's own name (a team's) when it isn't blank, else the first player's name,
/// else the member number as `#…`, else none (a hidden row, which the table names as hidden).
pub(crate) fn name_of(standing: &Standing) -> Option<String> {
    let player = standing.players.first();
    non_blank(standing.display_name.as_deref())
        .or_else(|| player.and_then(|p| non_blank(p.name.as_deref())))
        .or_else(|| {
            player
                .and_then(|p| non_blank(p.member.as_deref()))
                .map(|member| format!("#{member}"))
        })
}

/// One standings row: its name as [`name_of`] gives it, and its numbers.
pub(crate) fn row_of(standing: &Standing) -> TcgRow {
    let player = standing.players.first();
    TcgRow {
        rank: standing.rank,
        name: name_of(standing),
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

#[cfg(test)]
mod tests {
    use timtapper_tcg_plus::{Player, Standing};

    use super::{name_of, row_of};

    /// A one-player row as TCG+ sends it: an empty team name, the player under `players`.
    fn one_player(display_name: Option<&str>, name: Option<&str>, member: Option<&str>) -> Standing {
        Standing {
            rank: Some(1),
            display_name: display_name.map(str::to_owned),
            wins: Some(4),
            losses: Some(0),
            draws: Some(0),
            match_point: Some(12),
            game_win: None,
            omw: None,
            ogw: None,
            oomw: None,
            players: vec![Player {
                name: name.map(str::to_owned),
                member: member.map(str::to_owned),
            }],
            is_own_team: true,
            users_count: Some(1),
            is_user_data_hidden: false,
        }
    }

    #[test]
    fn a_blank_display_name_falls_back_to_the_players_name() {
        let row = one_player(Some(""), Some("Player A"), Some("0000000001"));
        assert_eq!(name_of(&row).as_deref(), Some("Player A"));
        assert_eq!(row_of(&row).name.as_deref(), Some("Player A"));
        assert_eq!(row_of(&row).member.as_deref(), Some("0000000001"));
    }

    #[test]
    fn a_team_name_wins_over_the_players() {
        let row = one_player(Some("Team Blue"), Some("Player A"), None);
        assert_eq!(name_of(&row).as_deref(), Some("Team Blue"));
    }

    #[test]
    fn a_blank_team_name_with_spaces_is_still_blank() {
        let row = one_player(Some("   "), Some("Player A"), None);
        assert_eq!(name_of(&row).as_deref(), Some("Player A"));
    }

    #[test]
    fn no_name_gives_the_member_number() {
        let row = one_player(Some(""), None, Some("0000000123"));
        assert_eq!(name_of(&row).as_deref(), Some("#0000000123"));
    }

    #[test]
    fn a_hidden_row_with_no_name_or_number_has_none() {
        let mut row = one_player(None, None, None);
        row.is_user_data_hidden = true;
        assert_eq!(name_of(&row), None, "the table names a hidden row");
        assert_eq!(row_of(&row).name, None);
    }
}
