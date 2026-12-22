/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:35:24.927322
+ Revised: 	2026/12/22 19:47:45.057783
*/

//! The round and event rules ported from `events/domain.py`: results, turn-order choice and records.

use timtapper_events::{Event, EventType, Game, GameResult, Kind, LeaderRef, Record, Round};

const W: Option<GameResult> = Some(GameResult::Win);
const L: Option<GameResult> = Some(GameResult::Loss);

fn game(game_no: u8, result: Option<GameResult>) -> Game {
    Game {
        game_no,
        result,
        ..Game::default()
    }
}

fn round(kind: Kind, best_of: u8, results: &[Option<GameResult>]) -> Round {
    let games = (1..).zip(results).map(|(no, r)| game(no, *r)).collect();
    let opponent = (kind != Kind::Bye).then(|| LeaderRef {
        code: "OP01-060".into(),
        name: "Donquixote".into(),
    });
    Round {
        source: timtapper_events::Source::Manual,
        table_no: None,
        opponent_name: None,
        opponent_member: None,
        user_set: std::collections::BTreeSet::default(),
        round_no: 1,
        kind,
        opponent,
        best_of,
        notes: String::new(),
        games,
    }
}

fn event(rounds: Vec<Round>) -> Event {
    Event {
        source: timtapper_events::Source::Manual,
        tcg_plus_event_id: None,
        refreshed_at: None,
        user_set: std::collections::BTreeSet::default(),
        id: 1,
        name: "Sunday locals".into(),
        event_type: EventType::from_key("locals").expect("a known type"),
        date: "2026-10-05".into(),
        leader: None,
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

#[test]
fn a_best_of_one_is_decided_by_its_game() {
    assert_eq!(round(Kind::Swiss, 1, &[W]).result(), W);
    assert_eq!(round(Kind::Swiss, 1, &[L]).result(), L);
    assert_eq!(round(Kind::Swiss, 1, &[None]).result(), None);
}

#[test]
fn a_best_of_three_needs_two_wins_or_two_losses() {
    assert_eq!(round(Kind::TopCut, 3, &[W]).result(), None);
    assert_eq!(round(Kind::TopCut, 3, &[W, L]).result(), None);
    assert_eq!(round(Kind::TopCut, 3, &[W, L, W]).result(), W);
    assert_eq!(round(Kind::TopCut, 3, &[L, L]).result(), L);
    assert_eq!(round(Kind::TopCut, 3, &[W, W]).result(), W);
}

#[test]
fn a_bye_is_won_without_games() {
    assert_eq!(round(Kind::Bye, 1, &[]).result(), W);
}

#[test]
fn top_cut_defaults_to_best_of_three_and_the_rest_to_one() {
    assert_eq!(Kind::TopCut.default_best_of(), 3);
    assert_eq!(Kind::Swiss.default_best_of(), 1);
    assert_eq!(Kind::Bye.default_best_of(), 1);
}

#[test]
fn game_one_chooser_is_only_what_was_noted() {
    let mut r = round(Kind::Swiss, 3, &[W]);
    assert_eq!(r.chose_turn(1), None);
    r.games[0].chose_turn = Some(true);
    assert_eq!(r.chose_turn(1), Some(true));
}

#[test]
fn the_loser_of_the_game_before_chooses_unless_noted_otherwise() {
    let mut r = round(Kind::TopCut, 3, &[L, W, None]);
    assert_eq!(r.chose_turn(2), Some(true), "lost game 1: you chose for game 2");
    assert_eq!(r.chose_turn(3), Some(false), "won game 2: they chose for game 3");
    r.games[2].chose_turn = Some(true);
    assert_eq!(r.chose_turn(3), Some(true), "a noted value overrides the rule");
}

#[test]
fn nobody_chose_after_an_unplayed_game() {
    let r = round(Kind::TopCut, 3, &[None]);
    assert_eq!(r.chose_turn(2), None);
}

#[test]
fn a_missing_game_reads_as_empty() {
    let r = round(Kind::TopCut, 3, &[W]);
    assert_eq!(
        r.game(3),
        Game {
            game_no: 3,
            ..Game::default()
        }
    );
}

#[test]
fn the_record_counts_decided_rounds_only() {
    let ev = event(vec![
        round(Kind::Swiss, 1, &[W]),
        round(Kind::Swiss, 1, &[L]),
        round(Kind::Bye, 1, &[]),
        round(Kind::TopCut, 3, &[W]),
    ]);
    assert_eq!(ev.record(), Record { wins: 2, losses: 1 });
}

#[test]
fn stored_keys_round_trip() {
    for kind in [Kind::Swiss, Kind::TopCut, Kind::Bye] {
        assert_eq!(Kind::from_key(kind.key()), Some(kind));
    }
    for result in [GameResult::Win, GameResult::Loss] {
        assert_eq!(GameResult::from_letter(result.letter()), Some(result));
    }
    for key in EventType::ALL {
        assert_eq!(EventType::from_key(key).map(EventType::key), Some(key));
    }
}

#[test]
fn unknown_keys_are_refused() {
    assert_eq!(Kind::from_key("draw"), None);
    assert_eq!(GameResult::from_letter("D"), None);
    assert_eq!(EventType::from_key("online"), None);
}
