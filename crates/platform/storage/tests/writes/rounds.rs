/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:39:27.163617
+ Revised: 	2026/12/15 14:04:37.560471
*/

//! Adding, changing and deleting rounds: numbering, byes, and best-of switching.

use timtapper_events::{EventStore, GameResult, Kind, NewRound, Refusal, RoundAt, RoundChange};

use crate::harness::{LEADERS, at, fresh, played, refusal, result, sample_event};

fn new_round(opponent: Option<&str>, kind: Kind, best_of: Option<u8>) -> NewRound {
    NewRound {
        opponent: opponent.map(Into::into),
        kind,
        best_of,
    }
}

fn change_kind(kind: Kind) -> RoundChange {
    RoundChange {
        kind: Some(kind),
        ..RoundChange::default()
    }
}

#[test]
fn rounds_are_numbered_and_editable() {
    let (_dir, mut store) = fresh();
    let ev = sample_event(&mut store);
    let numbers: Vec<u32> = ev.rounds.iter().map(|r| r.round_no).collect();
    assert_eq!(numbers, [1, 2, 3, 4]);
    assert_eq!(ev.rounds[3].result(), None);
    let change = RoundChange {
        notes: Some("time".into()),
        opponent: Some(Some(LEADERS[4].into())),
        ..RoundChange::default()
    };
    let r = store.update_round(at(&ev, 4), &change).expect("updated");
    assert_eq!(
        (r.notes.as_str(), r.opponent.map(|l| l.code)),
        ("time", Some(LEADERS[4].into()))
    );
    let lost = store
        .update_game(at(&ev, 4), 1, &result(Some(GameResult::Loss)))
        .expect("lost");
    assert_eq!(lost.result(), Some(GameResult::Loss));
    let cleared = store.update_game(at(&ev, 4), 1, &result(None)).expect("cleared");
    assert_eq!(cleared.result(), None);
}

#[test]
fn swiss_is_a_best_of_one_and_top_cut_a_best_of_three() {
    let (_dir, mut store) = fresh();
    let ev = sample_event(&mut store);
    let swiss = store.add_round(ev.id, &played(LEADERS[1])).expect("swiss");
    let top = store
        .add_round(ev.id, &new_round(Some(LEADERS[1]), Kind::TopCut, None))
        .expect("top cut");
    let games = |r: &timtapper_events::Round| r.games.iter().map(|g| g.game_no).collect::<Vec<_>>();
    assert_eq!((swiss.round_no, swiss.best_of, games(&swiss)), (5, 1, vec![1]));
    assert_eq!((top.kind, top.best_of, games(&top)), (Kind::TopCut, 3, vec![1, 2, 3]));
    let one = store
        .add_round(ev.id, &new_round(Some(LEADERS[1]), Kind::TopCut, Some(1)))
        .expect("bo1");
    assert_eq!(one.best_of, 1);
    let two = new_round(Some(LEADERS[1]), Kind::Swiss, Some(2));
    assert_eq!(refusal(store.add_round(ev.id, &two)), Refusal::InvalidBestOf);
}

#[test]
fn a_bye_has_no_opponent_and_no_games_and_is_won() {
    let (_dir, mut store) = fresh();
    let ev = sample_event(&mut store);
    let bye = store.add_round(ev.id, &new_round(None, Kind::Bye, None)).expect("bye");
    assert_eq!((bye.kind, bye.opponent.clone(), bye.games.len()), (Kind::Bye, None, 0));
    assert_eq!(bye.result(), Some(GameResult::Win));
    let refused = refusal(store.update_game(at(&ev, bye.round_no), 1, &result(Some(GameResult::Loss))));
    assert_eq!(refused, Refusal::ByeHasNoGames);
}

#[test]
fn a_bye_takes_no_opponent_and_a_played_round_needs_one() {
    let (_dir, mut store) = fresh();
    let ev = sample_event(&mut store);
    let with_opponent = new_round(Some(LEADERS[1]), Kind::Bye, None);
    assert_eq!(
        refusal(store.add_round(ev.id, &with_opponent)),
        Refusal::ByeHasNoOpponent
    );
    let without = new_round(None, Kind::Swiss, None);
    assert_eq!(refusal(store.add_round(ev.id, &without)), Refusal::OpponentRequired);
    let bye = store.add_round(ev.id, &new_round(None, Kind::Bye, None)).expect("bye");
    let bye_at = at(&ev, bye.round_no);
    assert_eq!(
        refusal(store.update_round(bye_at, &change_kind(Kind::Swiss))),
        Refusal::OpponentRequired
    );
    let opponent = RoundChange {
        opponent: Some(Some(LEADERS[1].into())),
        ..RoundChange::default()
    };
    assert_eq!(
        refusal(store.update_round(bye_at, &opponent)),
        Refusal::ByeHasNoOpponent
    );
}

#[test]
fn a_round_turned_into_a_bye_drops_its_opponent_and_games_and_back() {
    let (_dir, mut store) = fresh();
    let ev = sample_event(&mut store);
    // the round's noted games go with it, so the person confirms it
    assert!(matches!(
        refusal(store.update_round(at(&ev, 1), &change_kind(Kind::Bye))),
        Refusal::NotedGamesWouldBeDropped
    ));
    let confirmed = RoundChange {
        drop_noted: true,
        ..change_kind(Kind::Bye)
    };
    let bye = store.update_round(at(&ev, 1), &confirmed).expect("bye");
    assert_eq!(
        (bye.opponent.clone(), bye.games.len(), bye.result()),
        (None, 0, Some(GameResult::Win))
    );
    let back = RoundChange {
        kind: Some(Kind::TopCut),
        opponent: Some(Some(LEADERS[2].into())),
        ..RoundChange::default()
    };
    let back = store.update_round(at(&ev, 1), &back).expect("back");
    let results: Vec<_> = back.games.iter().map(|g| g.result).collect();
    assert_eq!(
        (back.opponent.map(|l| l.code), back.best_of),
        (Some(LEADERS[2].into()), 3)
    );
    assert_eq!(results, [None, None, None]);
}

#[test]
fn deleting_a_round_renumbers_the_later_ones() {
    let (_dir, mut store) = fresh();
    let ev = sample_event(&mut store);
    let opponents = |e: &timtapper_events::Event| -> Vec<Option<String>> {
        e.rounds
            .iter()
            .map(|r| r.opponent.as_ref().map(|l| l.code.clone()))
            .collect()
    };
    store.delete_round(at(&ev, 2)).expect("deleted");
    let now = store.event(ev.id).expect("reads");
    let numbers: Vec<u32> = now.rounds.iter().map(|r| r.round_no).collect();
    assert_eq!(numbers, [1, 2, 3]);
    let kept: Vec<_> = [0, 2, 3].iter().map(|&i| opponents(&ev)[i].clone()).collect();
    assert_eq!(opponents(&now), kept, "the same rounds, renumbered");
    store.delete_round(at(&ev, 1)).expect("deleted");
    assert_eq!(store.event(ev.id).expect("reads").rounds.len(), 2);
}

#[test]
fn a_missing_round_or_event_is_refused() {
    let (_dir, mut store) = fresh();
    assert_eq!(
        refusal(store.add_round(999_999, &played(LEADERS[0]))),
        Refusal::EventNotFound(999_999)
    );
    let nowhere = RoundAt {
        event_id: 999_999,
        round_no: 1,
    };
    let missing = Refusal::EventNotFound(999_999);
    assert_eq!(refusal(store.update_round(nowhere, &RoundChange::default())), missing);
    let ev = sample_event(&mut store);
    let round_9 = at(&ev, 9);
    let not_found = Refusal::RoundNotFound {
        event_id: ev.id,
        round_no: 9,
    };
    assert_eq!(refusal(store.delete_round(round_9)), not_found);
    assert_eq!(refusal(store.update_game(round_9, 1, &result(None))), not_found.clone());
    let unknown = RoundChange {
        opponent: Some(Some("OP99-999".into())),
        ..RoundChange::default()
    };
    assert_eq!(
        refusal(store.update_round(at(&ev, 1), &unknown)),
        Refusal::UnknownLeader("OP99-999".into())
    );
}

#[test]
fn an_event_takes_rounds_up_to_the_limit_and_one_more_after_a_delete() {
    let (_dir, mut store) = fresh();
    let ev = sample_event(&mut store);
    for _ in ev.rounds.len()..timtapper_events::ROUNDS_MAX {
        store.add_round(ev.id, &played(LEADERS[1])).expect("under the limit");
    }
    let past = refusal(store.add_round(ev.id, &played(LEADERS[1])));
    assert_eq!(past, Refusal::TooManyRounds);
    let full = store.event(ev.id).expect("reads");
    assert_eq!(full.rounds.len(), timtapper_events::ROUNDS_MAX);
    store.delete_round(at(&full, 1)).expect("deleted");
    store.add_round(ev.id, &played(LEADERS[1])).expect("room again");
}
