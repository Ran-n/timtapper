/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/13 16:44:07.054223
+ Revised: 	2026/12/21 14:27:54.245025
*/

//! The live projection: which ranks a Swiss record so far stands for in a field of known size.

use proptest::prelude::*;
use timtapper_events::{Event, EventType, Game, GameResult, Kind, MAX_SWISS_ROUNDS, Projection, Round, standing};

const W: GameResult = GameResult::Win;
const L: GameResult = GameResult::Loss;

fn round(round_no: u32, kind: Kind, result: Option<GameResult>) -> Round {
    Round {
        source: timtapper_events::Source::Manual,
        table_no: None,
        opponent_name: None,
        opponent_member: None,
        user_set: std::collections::BTreeSet::default(),
        round_no,
        kind,
        opponent: None,
        best_of: 1,
        notes: String::new(),
        games: vec![Game {
            game_no: 1,
            result,
            ..Game::default()
        }],
    }
}

fn event(players: Option<u32>, rounds: Vec<Round>) -> Event {
    Event {
        source: timtapper_events::Source::Manual,
        tcg_plus_event_id: None,
        refreshed_at: None,
        user_set: std::collections::BTreeSet::default(),
        id: 1,
        name: "e1".into(),
        event_type: EventType::from_key("regional").expect("known"),
        date: "2026-01-01".into(),
        leader: None,
        notes: String::new(),
        rounds,
        placement: None,
        players,
        dropped: false,
        set_code: None,
    }
}

fn swiss(results: &[GameResult]) -> Vec<Round> {
    (1..)
        .zip(results)
        .map(|(no, r)| round(no, Kind::Swiss, Some(*r)))
        .collect()
}

fn ranks(from: u32, to: u32, players: u32) -> Projection {
    Projection { from, to, players }
}

#[test]
fn known_fields_give_the_formulas_ranks() {
    assert_eq!(standing(8, 3, 3), Some(ranks(1, 1, 8)), "one player of eight goes 3-0");
    assert_eq!(standing(8, 3, 2), Some(ranks(2, 4, 8)));
    assert_eq!(standing(8, 3, 0), Some(ranks(8, 8, 8)));
    // 300 after 4 rounds: 18.75 at 4-0, then 75 at 3-1
    assert_eq!(standing(300, 4, 3), Some(ranks(20, 94, 300)));
    assert_eq!(standing(300, 4, 3).expect("ranks").middle(), 57);
}

#[test]
fn nothing_to_project_gives_none() {
    assert_eq!(standing(0, 3, 1), None, "no players");
    assert_eq!(standing(8, 0, 0), None, "no rounds");
    assert_eq!(standing(8, 2, 3), None, "more wins than rounds");
    assert_eq!(
        standing(8, MAX_SWISS_ROUNDS + 1, 1),
        None,
        "more rounds than any event has"
    );
    // 20 rounds and 10 wins among 4 294 967 295 players: the 1-in-2 middle of the field, exact to the player
    assert_eq!(
        standing(u32::MAX, MAX_SWISS_ROUNDS, MAX_SWISS_ROUNDS / 2),
        Some(ranks(1_769_103_361, 2_525_863_935, u32::MAX))
    );
    assert_eq!(standing(8, 3, 1), Some(ranks(5, 7, 8)), "3 rounds, 1 win, 8 players");
}

#[test]
fn an_event_projects_its_decided_swiss_rounds() {
    assert_eq!(
        event(Some(300), swiss(&[W, W, L, W])).projection(),
        Some(ranks(20, 94, 300))
    );
    assert_eq!(event(None, swiss(&[W, W])).projection(), None, "no player count");
    assert_eq!(event(Some(300), Vec::new()).projection(), None, "no rounds yet");
    assert_eq!(
        event(Some(8), vec![round(1, Kind::Swiss, None)]).projection(),
        None,
        "being played"
    );
}

#[test]
fn byes_count_as_wins_and_top_cut_rounds_do_not_count() {
    let mut rounds = swiss(&[W, W]);
    rounds.push(round(3, Kind::Bye, None));
    assert_eq!(event(Some(8), rounds.clone()).projection(), standing(8, 3, 3));
    rounds.push(round(4, Kind::TopCut, Some(L)));
    rounds.push(round(5, Kind::Swiss, None));
    assert_eq!(event(Some(8), rounds).projection(), standing(8, 3, 3));
}

#[test]
fn a_placement_or_a_drop_ends_the_projection() {
    let mut placed = event(Some(8), swiss(&[W, W, W]));
    placed.placement = Some(1);
    assert_eq!(placed.projection(), None);
    let mut dropped = event(Some(8), swiss(&[L, L]));
    dropped.dropped = true;
    assert_eq!(dropped.projection(), None);
}

proptest! {
    /// From the best record to the worst, the ranges start at 1, end at the last player, run in order and leave
    /// no rank out.
    #[test]
    fn the_records_of_a_round_cover_the_field_in_order(players in 1u32..=5000, rounds in 1usize..=MAX_SWISS_ROUNDS) {
        let all: Vec<Projection> = (0..=rounds).rev().map(|w| standing(players, rounds, w).expect("ranks")).collect();
        prop_assert_eq!(all[0].from, 1);
        prop_assert_eq!(all[all.len() - 1].to, players);
        for p in &all {
            prop_assert!(1 <= p.from && p.from <= p.to && p.to <= players);
        }
        for pair in all.windows(2) {
            prop_assert!(pair[1].from >= pair[0].from, "in order: {:?}", pair);
            prop_assert!(pair[1].from <= pair[0].to + 1, "no rank left out: {:?}", pair);
        }
    }
}
