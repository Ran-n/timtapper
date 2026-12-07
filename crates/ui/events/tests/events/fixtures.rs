/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:53:22.903912
+ Revised: 	2026/12/05 22:26:55.860104
*/

//! The events the tests show.

use timtapper_events::{Event, EventType, Game, GameResult, Kind, LeaderRef, Round};

fn leader(name: &str) -> LeaderRef {
    LeaderRef {
        code: "OP01-001".into(),
        name: name.into(),
    }
}

fn round(round_no: u32, kind: Kind, result: Option<GameResult>) -> Round {
    let is_bye = kind == Kind::Bye;
    Round {
        round_no,
        kind,
        opponent: (!is_bye).then(|| leader("Donquixote Doflamingo")),
        best_of: 1,
        notes: String::new(),
        games: if is_bye {
            vec![]
        } else {
            vec![Game {
                game_no: 1,
                result,
                ..Game::default()
            }]
        },
    }
}

pub fn locals() -> Event {
    Event {
        id: 7,
        name: "Sunday locals".into(),
        event_type: EventType::from_key("locals").expect("known"),
        date: "2026-10-05".into(),
        leader: Some(leader("Roronoa Zoro")),
        notes: String::new(),
        rounds: vec![
            round(1, Kind::Swiss, Some(GameResult::Win)),
            round(2, Kind::Bye, None),
            round(3, Kind::TopCut, Some(GameResult::Loss)),
        ],
        placement: Some(3),
        players: Some(32),
        dropped: false,
        set_code: None,
    }
}
