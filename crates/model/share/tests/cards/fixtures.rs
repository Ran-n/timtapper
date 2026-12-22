/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 22:26:21.756249
+ Revised: 	2026/12/22 19:47:45.193052
*/

//! The same events and leaders as the Python card goldens (`tests/share/test_card_snapshots.py`), so the two
//! renderers draw the same cards.

use timtapper_events::{Event, EventType, Game, GameResult, Kind, LeaderRef, Round};
use timtapper_share::{CardLeader, Leaders};

/// The four leaders: code, name and colours.
pub const LEADERS: [(&str, &str, &[&str]); 4] = [
    ("OP09-061", "Monkey.D.Luffy", &["Purple", "Black"]),
    ("OP09-001", "Shanks", &["Red"]),
    ("OP01-060", "Donquixote Doflamingo", &["Blue"]),
    ("OP07-038", "Boa Hancock", &["Blue"]),
];

/// The four leaders with their bundled portraits.
pub fn leaders() -> Leaders {
    LEADERS
        .iter()
        .map(|(code, name, colors)| {
            let path = format!(
                "{}/../../app/timtapper/assets/leaders/{code}.webp",
                env!("CARGO_MANIFEST_DIR")
            );
            let portrait = image::open(&path).expect("bundled portrait").to_rgb8();
            let leader = CardLeader {
                code: (*code).into(),
                name: (*name).into(),
                colors: colors.iter().map(|c| (*c).to_owned()).collect(),
                portrait: Some(portrait),
            };
            ((*code).to_owned(), leader)
        })
        .collect()
}

/// Leader `i`, 1-based as in the Python fixture.
pub fn leader_ref(i: usize) -> LeaderRef {
    let (code, name, _) = LEADERS[i - 1];
    LeaderRef {
        code: code.into(),
        name: name.into(),
    }
}

fn game(game_no: u8, (letter, first, chose): (&str, bool, Option<bool>)) -> Game {
    Game {
        game_no,
        result: GameResult::from_letter(letter),
        went_first: Some(first),
        chose_turn: chose,
    }
}

/// A Swiss best of 1 against leader `opp`: its result letter, whether you went first, and whether you won the die.
pub fn swiss(no: u32, opp: usize, (letter, first, die): (&str, bool, Option<bool>)) -> Round {
    Round {
        source: timtapper_events::Source::Manual,
        table_no: None,
        opponent_name: None,
        opponent_member: None,
        user_set: std::collections::BTreeSet::default(),
        round_no: no,
        kind: Kind::Swiss,
        opponent: Some(leader_ref(opp)),
        best_of: 1,
        notes: String::new(),
        games: vec![game(1, (letter, first, die))],
    }
}

/// A round with a bye.
fn bye_round() -> Round {
    Round {
        source: timtapper_events::Source::Manual,
        table_no: None,
        opponent_name: None,
        opponent_member: None,
        user_set: std::collections::BTreeSet::default(),
        round_no: 1,
        kind: Kind::Bye,
        opponent: None,
        best_of: 1,
        notes: String::new(),
        games: vec![],
    }
}

/// The top cut: a best of 3 against leader 3.
fn top_cut_round() -> Round {
    Round {
        source: timtapper_events::Source::Manual,
        table_no: None,
        opponent_name: None,
        opponent_member: None,
        user_set: std::collections::BTreeSet::default(),
        round_no: 5,
        kind: Kind::TopCut,
        opponent: Some(leader_ref(3)),
        best_of: 3,
        notes: String::new(),
        games: vec![
            game(1, ("L", true, Some(true))),
            game(2, ("W", false, None)),
            game(3, ("W", true, None)),
        ],
    }
}

/// A bye, Swiss rounds, a top-cut best of 3, the standing with its bracket and a title long enough to wrap.
pub fn event() -> Event {
    let bye = bye_round();
    let top_cut = top_cut_round();
    Event {
        source: timtapper_events::Source::Manual,
        tcg_plus_event_id: None,
        refreshed_at: None,
        user_set: std::collections::BTreeSet::default(),
        id: 1,
        name: "Regional Championship Madrid — Day 2".into(),
        event_type: EventType::from_key("regional").expect("a type"),
        date: "2026-10-10".into(),
        leader: Some(leader_ref(1)),
        notes: String::new(),
        store: String::new(),
        rounds: vec![
            bye,
            swiss(2, 2, ("W", true, Some(true))),
            swiss(3, 3, ("L", false, Some(false))),
            swiss(4, 4, ("W", true, None)),
            top_cut,
        ],
        placement: Some(3),
        players: Some(64),
        dropped: false,
        finished: false,
        set_code: Some("OP16".into()),
    }
}

/// Four Swiss rounds at a locals.
pub fn other() -> Event {
    let plays = [
        (2, "W", true, true),
        (3, "W", false, false),
        (4, "L", true, false),
        (2, "W", false, true),
    ];
    Event {
        source: timtapper_events::Source::Manual,
        tcg_plus_event_id: None,
        refreshed_at: None,
        user_set: std::collections::BTreeSet::default(),
        id: 2,
        name: "Thursday locals".into(),
        event_type: EventType::from_key("locals").expect("a type"),
        date: "2026-10-06".into(),
        leader: Some(leader_ref(1)),
        notes: String::new(),
        store: String::new(),
        rounds: (10..)
            .zip(plays)
            .map(|(no, (opp, letter, first, die))| swiss(no, opp, (letter, first, Some(die))))
            .collect(),
        placement: None,
        players: None,
        dropped: false,
        finished: false,
        set_code: None,
    }
}
