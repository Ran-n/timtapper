/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:39:26.964025
+ Revised: 	2026/12/02 21:15:26.982683
*/

//! Changing games: best-of-3 results, who chose the turn order, and games that weren't stored.

use timtapper_events::{EventStore, GameChange, GameResult, Kind, NewRound, Refusal};

use crate::harness::{LEADERS, at, fresh, result, sample_event};

const W: Option<GameResult> = Some(GameResult::Win);
const L: Option<GameResult> = Some(GameResult::Loss);

fn top_cut() -> NewRound {
    NewRound {
        opponent: Some(LEADERS[1].into()),
        kind: Kind::TopCut,
        best_of: None,
    }
}

#[test]
fn a_best_of_three_is_won_by_whoever_wins_two() {
    let cases: [(&[Option<GameResult>], Option<GameResult>); 6] = [
        (&[], None),
        (&[W], None),
        (&[W, W], W),
        (&[L, W], None),
        (&[L, W, L], L),
        (&[W, L, W], W),
    ];
    for (results, expected) in cases {
        let (_dir, mut store) = fresh();
        let ev = sample_event(&mut store);
        let r = store.add_round(ev.id, &top_cut()).expect("added");
        let here = at(&ev, r.round_no);
        let mut r = r;
        for (game_no, played) in (1..).zip(results) {
            r = store.update_game(here, game_no, &result(*played)).expect("played");
        }
        assert_eq!(r.result(), expected, "{results:?}");
        let last = store.event(ev.id).expect("reads").rounds.pop().expect("a round");
        assert_eq!(last.result(), expected);
    }
}

#[test]
fn later_games_follow_the_rule_unless_overridden() {
    let (_dir, mut store) = fresh();
    let ev = sample_event(&mut store);
    let r = store.add_round(ev.id, &top_cut()).expect("added");
    let here = at(&ev, r.round_no);
    assert_eq!(r.chose_turn(2), None, "game 1 not played yet");
    let r = store.update_game(here, 1, &result(L)).expect("lost");
    assert!(
        r.chose_turn(2) == Some(true) && r.chose_by_rule(2),
        "you lost game 1, so you chose"
    );
    let override_ = GameChange {
        result: Some(W),
        chose_turn: Some(Some(false)),
        ..GameChange::default()
    };
    let r = store.update_game(here, 2, &override_).expect("won");
    assert!(
        r.chose_turn(2) == Some(false) && !r.chose_by_rule(2),
        "an override wins over the rule"
    );
    assert_eq!(r.chose_turn(3), Some(false), "you won game 2: they chose");
}

#[test]
fn a_game_outside_the_best_of_is_refused() {
    let (_dir, mut store) = fresh();
    let ev = sample_event(&mut store);
    for game_no in [0, 2] {
        let refused = crate::harness::refusal(store.update_game(at(&ev, 1), game_no, &result(W)));
        assert_eq!(refused, Refusal::NoSuchGame { game_no, best_of: 1 });
        assert_eq!(
            refused.to_string(),
            format!("game {game_no} is not part of a best of 1")
        );
    }
}

#[test]
fn a_round_without_stored_games_gets_one_on_its_first_edit() {
    // regression: rounds can predate their game rows (written outside the repository)
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("timtapper.db");
    {
        let (_src, mut store) = fresh();
        let ev = sample_event(&mut store);
        assert_eq!(ev.id, store.events().expect("reads")[0].id);
        std::fs::write(&path, store.to_bytes().expect("bytes")).expect("written");
    }
    let conn = rusqlite::Connection::open(&path).expect("opens");
    conn.execute(
        "DELETE FROM game WHERE match_id = (SELECT id FROM \"match\" WHERE round_no = 4)",
        [],
    )
    .expect("games removed");
    drop(conn);
    let mut store = timtapper_storage::SqliteStore::open(&path).expect("opens");
    let ev = store.events().expect("reads").remove(0);
    assert!(ev.rounds[3].games.is_empty());
    let r = store.update_game(at(&ev, 4), 1, &result(W)).expect("first edit");
    assert_eq!(r.result(), W);
}
