/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:02:26.943615
+ Revised: 	2026/12/22 23:20:17.835292
*/

//! Builders for the stats tests, shaped like the Python tests' `rnd`, `bo3`, `bye` and `ev` helpers. Leaders are
//! numbered as in those tests; the number becomes the code `L<nn>`, so leaders sort by their number.

use timtapper_events::{Event, EventType, Game, GameResult, Kind, LeaderRef, Round};

pub const W: Option<GameResult> = Some(GameResult::Win);
pub const L: Option<GameResult> = Some(GameResult::Loss);

pub fn leader(no: u32) -> LeaderRef {
    LeaderRef {
        code: format!("L{no:02}"),
        name: format!("Leader {no}"),
    }
}

/// One game's result, whether you went first, whether you chose the turn order.
pub type Played = (Option<GameResult>, Option<bool>, Option<bool>);

/// A best of 1 against leader `opp`: Swiss, or top cut when `kind` says so.
pub fn rnd(round_no: u32, opp: u32, game: Played, kind: Kind) -> Round {
    played(round_no, opp, (kind, 1), &[game])
}

/// A best of 3 against leader `opp` with these games.
pub fn bo3(round_no: u32, opp: u32, games: &[Played], kind: Kind) -> Round {
    played(round_no, opp, (kind, 3), games)
}

fn played(round_no: u32, opp: u32, (kind, best_of): (Kind, u8), games: &[Played]) -> Round {
    let games = (1..)
        .zip(games)
        .map(|(game_no, &(result, went_first, chose_turn))| Game {
            game_no,
            result,
            went_first,
            chose_turn,
        })
        .collect();
    Round {
        source: timtapper_events::Source::Manual,
        table_no: None,
        opponent_name: None,
        opponent_member: None,
        user_set: std::collections::BTreeSet::default(),
        round_no,
        kind,
        opponent: Some(leader(opp)),
        best_of,
        notes: String::new(),
        games,
    }
}

/// A Swiss best of 1 with only a result.
pub fn won_lost(round_no: u32, opp: u32, result: Option<GameResult>) -> Round {
    rnd(round_no, opp, (result, None, None), Kind::Swiss)
}

/// `round` with the opponent's name and TCG+ member number, as an import gives them.
pub fn named(mut round: Round, name: &str, member: Option<&str>) -> Round {
    round.opponent_name = Some(name.into());
    round.opponent_member = member.map(Into::into);
    round
}

pub fn bye(round_no: u32) -> Round {
    Round {
        source: timtapper_events::Source::Manual,
        table_no: None,
        opponent_name: None,
        opponent_member: None,
        user_set: std::collections::BTreeSet::default(),
        round_no,
        kind: Kind::Bye,
        opponent: None,
        best_of: 1,
        notes: String::new(),
        games: Vec::new(),
    }
}

/// Event `id` named `e<id>`, a locals on 2026-01-01 with leader 1; change fields with struct update syntax.
pub fn ev(id: i64, rounds: Vec<Round>) -> Event {
    Event {
        source: timtapper_events::Source::Manual,
        tcg_plus_event_id: None,
        refreshed_at: None,
        user_set: std::collections::BTreeSet::default(),
        id,
        name: format!("e{id}"),
        event_type: EventType::from_key("locals").expect("known"),
        date: "2026-01-01".into(),
        leader: Some(leader(1)),
        notes: String::new(),
        store: String::new(),
        rounds,
        placement: None,
        players: None,
        dropped: false,
        finished: false,
        set_code: None,
    }
}

pub fn of_type(key: &str) -> EventType {
    EventType::from_key(key).expect("known")
}
