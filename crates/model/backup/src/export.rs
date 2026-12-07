/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:39:03.623938
+ Revised: 	2026/12/05 21:44:33.785535
*/

//! Writing a backup: every event and round as one JSON file, format version 3, laid out byte for byte as the
//! Python app's `export_backup` writes it (`json.dumps(…, ensure_ascii=False, indent=1)`), so either app restores
//! the other's file. Leaders and sets are referred to by code, so a backup restores on any install.

use serde::Serialize;
use serde_json::ser::{PrettyFormatter, Serializer};
use timtapper_events::{Event, Game, Round};

use crate::{FORMAT, VERSION};

#[derive(Serialize)]
struct File<'a> {
    format: &'static str,
    version: u64,
    exported: &'a str,
    events: Vec<EventOut<'a>>,
}

#[derive(Serialize)]
struct EventOut<'a> {
    name: &'a str,
    event_type: &'static str,
    date: &'a str,
    leader: Option<&'a str>,
    notes: &'a str,
    placement: Option<u32>,
    players: Option<u32>,
    dropped: bool,
    set: Option<&'a str>,
    rounds: Vec<RoundOut<'a>>,
}

#[derive(Serialize)]
struct RoundOut<'a> {
    kind: &'static str,
    /// `null` for a bye.
    opponent: Option<&'a str>,
    best_of: u8,
    notes: &'a str,
    /// Game i is the i-th entry; `chose_turn` as noted (`null` in a later game: by the rules).
    games: Vec<GameOut>,
}

#[derive(Serialize)]
struct GameOut {
    result: Option<&'static str>,
    went_first: Option<bool>,
    chose_turn: Option<bool>,
}

fn game(g: Game) -> GameOut {
    GameOut {
        result: g.result.map(timtapper_events::GameResult::letter),
        went_first: g.went_first,
        chose_turn: g.chose_turn,
    }
}

fn round(r: &Round) -> RoundOut<'_> {
    RoundOut {
        kind: r.kind.key(),
        opponent: r.opponent.as_ref().map(|l| l.code.as_str()),
        best_of: r.best_of,
        notes: &r.notes,
        games: r.games.iter().copied().map(game).collect(),
    }
}

fn event(ev: &Event) -> EventOut<'_> {
    EventOut {
        name: &ev.name,
        event_type: ev.event_type.key(),
        date: &ev.date,
        leader: ev.leader.as_ref().map(|l| l.code.as_str()),
        notes: &ev.notes,
        placement: ev.placement,
        players: ev.players,
        dropped: ev.dropped,
        set: ev.set_code.as_deref(),
        rounds: ev.rounds.iter().map(round).collect(),
    }
}

/// The backup of `events`, stamped `exported` (an ISO 8601 UTC time to the second, e.g.
/// `2026-12-02T10:15:00+00:00`, as the Python app writes it).
///
/// # Errors
/// [`serde_json::Error`] when the JSON can't be written (it always can: every value is text, a number or a flag).
pub fn export_backup(events: &[Event], exported: &str) -> Result<Vec<u8>, serde_json::Error> {
    let file = File {
        format: FORMAT,
        version: VERSION,
        exported,
        events: events.iter().map(event).collect(),
    };
    let mut out = Vec::new();
    let mut writer = Serializer::with_formatter(&mut out, PrettyFormatter::with_indent(b" "));
    file.serialize(&mut writer)?;
    tracing::info!(count = events.len(), "exported events");
    Ok(out)
}
