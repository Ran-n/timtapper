/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:02:26.516796
+ Revised: 	2026/12/22 19:47:45.025655
*/

//! Records: counting, win rate, the label, and an event's game record (`tests/stats/test_compute.py`).

use proptest::prelude::*;
use timtapper_events::{Event, EventType, Game, GameResult, Kind, Record, Round};

const W: GameResult = GameResult::Win;
const L: GameResult = GameResult::Loss;

#[test]
fn a_record_counts_wins_and_losses() {
    let rec = Record::default().counting(W).counting(W).counting(L);
    assert_eq!((rec.wins, rec.losses, rec.games()), (2, 1, 3));
    assert!((rec.win_rate().expect("a rate") - 2.0 / 3.0).abs() < 1e-12);
    assert_eq!(rec.label(), "2-1");
    assert_eq!(Record { wins: 3, losses: 1 }.label(), "3-1");
    assert_eq!(Record::default().win_rate(), None);
}

#[test]
fn rates_compare_exactly() {
    let two_of_three = Record { wins: 2, losses: 1 };
    let four_of_six = Record { wins: 4, losses: 2 };
    assert!(!two_of_three.rate_below(four_of_six) && !four_of_six.rate_below(two_of_three));
    assert!(Record { wins: 1, losses: 1 }.rate_below(two_of_three));
    assert!(
        Record::default().rate_below(two_of_three),
        "an empty record is a rate of 0"
    );
    assert!(!Record { wins: 0, losses: 3 }.rate_below(Record::default()));
}

fn round(round_no: u32, results: &[Option<GameResult>]) -> Round {
    let games = (1..)
        .zip(results)
        .map(|(game_no, result)| Game {
            game_no,
            result: *result,
            ..Game::default()
        })
        .collect();
    let best_of = if results.len() > 1 { 3 } else { 1 };
    Round {
        source: timtapper_events::Source::Manual,
        table_no: None,
        opponent_name: None,
        opponent_member: None,
        user_set: std::collections::BTreeSet::default(),
        round_no,
        kind: Kind::Swiss,
        opponent: None,
        best_of,
        notes: String::new(),
        games,
    }
}

#[test]
fn an_events_game_record_counts_every_decided_game() {
    let ev = Event {
        source: timtapper_events::Source::Manual,
        tcg_plus_event_id: None,
        refreshed_at: None,
        user_set: std::collections::BTreeSet::default(),
        id: 1,
        name: "e1".into(),
        event_type: EventType::from_key("locals").expect("known"),
        date: "2026-01-01".into(),
        leader: None,
        notes: String::new(),
        store: String::new(),
        rounds: vec![
            round(1, &[Some(W), Some(L), Some(W)]),
            round(2, &[Some(L)]),
            round(3, &[None]),
        ],
        placement: None,
        players: None,
        dropped: false,
        finished: false,
        set_code: None,
    };
    assert_eq!(ev.games_record(), Record { wins: 2, losses: 2 });
}

proptest! {
    #[test]
    fn the_label_reads_back_as_the_record(results in prop::collection::vec(prop_oneof![Just(W), Just(L)], 0..30)) {
        let rec = Record::of(results.iter().copied());
        let parts: Vec<usize> = rec.label().split('-').map(|p| p.parse().expect("a number")).collect();
        prop_assert_eq!(parts, vec![rec.wins, rec.losses]);
        prop_assert_eq!(rec.games(), results.len());
    }
}
