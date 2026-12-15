/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:41:56.681530
+ Revised: 	2026/12/15 15:01:57.625030
*/

//! The demo events the rendered tests run on: the Python app's (1.5.0) driver (`scripts/demo_driver.py`),
//! dated back from a fixed day so dates on screen never change between runs. Every kind of round is in it: a best of 1
//! won and lost, a round with nothing noted, a top-cut best of 3 and a bye.

use timtapper_events::{
    EventChange, EventStore, EventType, GameChange, GameResult, Kind, NewEvent, NewRound, RoundAt, StoreError,
};

/// Your leader in every demo event (Monkey.D.Luffy).
const OWN_LEADER: &str = "OP09-061";
/// The set every demo event was played in.
const SET: &str = "OP16";

/// One game: the result, whether you went first, whether you won the die roll or chose.
type Game = (Option<GameResult>, Option<bool>, Option<bool>);

/// A demo round.
enum Spec {
    /// A Swiss best of 1 against the leader.
    Single(&'static str, Game),
    /// A top-cut best of 3 against the leader.
    TopCut(&'static str, [Game; 3]),
    /// A bye.
    Bye,
}

/// A demo event: name, type, date, placement and players, rounds.
struct Demo {
    name: &'static str,
    kind: &'static str,
    date: &'static str,
    standing: (Option<u32>, Option<u32>),
    rounds: &'static [Spec],
}

const W: Option<GameResult> = Some(GameResult::Win);
const L: Option<GameResult> = Some(GameResult::Loss);
const Y: Option<bool> = Some(true);
const N: Option<bool> = Some(false);

/// Oldest first; the last is the newest event. Index 8's leader (Eustass"Captain"Kid) has no spaces in its name.
const EVENTS: [Demo; 5] = [
    Demo {
        name: "Sunday locals",
        kind: "locals",
        date: "2026-09-22",
        standing: (None, Some(10)),
        rounds: &[
            Spec::Single("OP01-060", (L, N, N)),
            Spec::Single("OP05-002", (W, Y, Y)),
            Spec::Single("ST22-001", (W, Y, N)),
            Spec::Single("OP09-001", (L, N, Y)),
        ],
    },
    Demo {
        name: "Treasure Cup Madrid",
        kind: "treasure_cup",
        date: "2026-09-29",
        standing: (Some(5), Some(40)),
        rounds: &[
            Spec::Bye,
            Spec::Single("OP12-061", (W, Y, Y)),
            Spec::Single("OP07-038", (W, N, N)),
            Spec::Single("OP11-062", (L, Y, Y)),
        ],
    },
    Demo {
        name: "Testing with Dani",
        kind: "testing",
        date: "2026-10-03",
        standing: (None, None),
        rounds: &[
            Spec::Single("OP09-001", (L, N, N)),
            Spec::Single("OP09-001", (W, Y, Y)),
            Spec::Single("OP09-001", (W, Y, N)),
            Spec::Single("OP05-002", (L, N, Y)),
        ],
    },
    Demo {
        name: "Thursday locals",
        kind: "locals",
        date: "2026-10-06",
        standing: (Some(1), Some(12)),
        rounds: &[
            Spec::Single("ST22-001", (W, Y, Y)),
            Spec::Single("OP11-062", (L, N, N)),
            Spec::Single("OP01-060", (W, Y, N)),
            Spec::Single("OP03-022", (W, N, Y)),
            // you had the higher seed and chose for game 1; the loser chose after
            Spec::TopCut("OP07-038", [(L, Y, Y), (W, N, None), (W, Y, None)]),
        ],
    },
    Demo {
        name: "Store championship",
        kind: "regional",
        date: "2026-10-10",
        standing: (Some(3), Some(32)),
        rounds: &[
            Spec::Single("OP09-001", (W, Y, Y)),
            Spec::Single("OP01-060", (W, N, N)),
            Spec::Single("OP05-002", (L, Y, N)),
            Spec::Single("OP07-038", (W, Y, Y)),
            Spec::Single("OP10-099", (None, None, None)),
        ],
    },
];

/// Stores the demo events; returns the newest one's id.
///
/// # Errors
/// The store refused a write.
pub fn seed(store: &mut impl EventStore) -> Result<i64, StoreError> {
    let mut newest = 0;
    for demo in &EVENTS {
        newest = event(store, demo)?;
    }
    Ok(newest)
}

fn event(store: &mut impl EventStore, demo: &Demo) -> Result<i64, StoreError> {
    let event_type =
        EventType::from_key(demo.kind).ok_or_else(|| StoreError::Database(format!("no event type {}", demo.kind)))?;
    let new = NewEvent {
        name: demo.name.into(),
        event_type,
        date: demo.date.into(),
        leader: Some(OWN_LEADER.into()),
    };
    let id = store.create_event(&new)?.id;
    let (placement, players) = demo.standing;
    let change = EventChange {
        set_code: Some(Some(SET.into())),
        placement: Some(placement),
        players: Some(players),
        ..EventChange::default()
    };
    store.update_event(id, &change)?;
    for spec in demo.rounds {
        round(store, id, spec)?;
    }
    Ok(id)
}

fn round(store: &mut impl EventStore, event_id: i64, spec: &Spec) -> Result<(), StoreError> {
    let (opponent, kind, games): (Option<&str>, Kind, &[Game]) = match spec {
        Spec::Single(code, game) => (Some(code), Kind::Swiss, std::slice::from_ref(game)),
        Spec::TopCut(code, games) => (Some(code), Kind::TopCut, games),
        Spec::Bye => (None, Kind::Bye, &[]),
    };
    let best_of = u8::try_from(games.len()).ok().filter(|n| *n > 1);
    let new = NewRound {
        opponent: opponent.map(Into::into),
        kind,
        best_of,
    };
    let round_no = store.add_round(event_id, &new)?.round_no;
    let at = RoundAt { event_id, round_no };
    for (game_no, (result, went_first, chose_turn)) in (1..).zip(games) {
        let change = GameChange {
            result: Some(*result),
            went_first: Some(*went_first),
            chose_turn: Some(*chose_turn),
        };
        store.update_game(at, game_no, &change)?;
    }
    Ok(())
}
