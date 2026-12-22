/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:41:56.709938
+ Revised: 	2026/12/22 17:06:14.480299
*/

//! An event as the tests read it: every stored field, its rounds and their games.

use serde_json::{Value, json};
use timtapper_events::{Event, GameResult, Round};

/// `event` as JSON.
pub fn event_json(event: &Event) -> Value {
    json!({
        "id": event.id,
        "name": event.name,
        "type": event.event_type.key(),
        "date": event.date,
        "leader": event.leader.as_ref().map(|l| &l.code),
        "notes": event.notes,
        "placement": event.placement,
        "players": event.players,
        "dropped": event.dropped,
        "finished": event.finished,
        "set": event.set_code,
        "rounds": event.rounds.iter().map(round_json).collect::<Vec<_>>(),
    })
}

fn round_json(round: &Round) -> Value {
    let games: Vec<Value> = round
        .games
        .iter()
        .map(|g| {
            json!({
                "game": g.game_no,
                "result": g.result.map(GameResult::letter),
                "went_first": g.went_first,
                "chose_turn": g.chose_turn,
            })
        })
        .collect();
    json!({
        "round": round.round_no,
        "kind": round.kind.key(),
        "opponent": round.opponent.as_ref().map(|l| &l.code),
        "best_of": round.best_of,
        "notes": round.notes,
        "games": games,
    })
}
