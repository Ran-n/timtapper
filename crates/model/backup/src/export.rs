/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:39:03.623938
+ Revised: 	2026/12/22 19:47:44.784734
*/

//! Writing a backup: every event and round as one JSON file, format version 4. Versions 1 to 3 are laid out as the
//! Python app's `export_backup` writes them (`json.dumps(…, ensure_ascii=False, indent=1)`); version 4 adds the Bandai
//! TCG+ fields (where a row came from, the person's marks, each round's standings) and is for this app to read.
//! Leaders and sets are referred to by code, so a backup restores on any install.

use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::ser::{PrettyFormatter, Serializer};
use timtapper_events::{Event, EventField, Game, Round, RoundField, Source, StandingRow};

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
    store: &'a str,
    placement: Option<u32>,
    players: Option<u32>,
    dropped: bool,
    finished: bool,
    set: Option<&'a str>,
    rounds: Vec<RoundOut<'a>>,
    source: &'static str,
    tcg_plus_event_id: Option<i64>,
    refreshed_at: Option<&'a str>,
    user_set: Vec<&'static str>,
    standings: Vec<StandingOut<'a>>,
}

#[derive(Serialize)]
struct RoundOut<'a> {
    kind: &'static str,
    /// `null` for a bye, and for a played round whose leader isn't picked yet.
    opponent: Option<&'a str>,
    best_of: u8,
    notes: &'a str,
    /// Game i is the i-th entry; `chose_turn` as noted (`null` in a later game: by the rules).
    games: Vec<GameOut>,
    source: &'static str,
    table: Option<&'a str>,
    opponent_name: Option<&'a str>,
    opponent_member: Option<&'a str>,
    user_set: Vec<String>,
}

#[derive(Serialize)]
struct GameOut {
    result: Option<&'static str>,
    went_first: Option<bool>,
    chose_turn: Option<bool>,
}

/// One row of a saved standings table, with the round it was saved after.
#[derive(Serialize)]
struct StandingOut<'a> {
    round: u32,
    position: u32,
    rank: u32,
    player: &'a str,
    member: Option<&'a str>,
    wins: u32,
    losses: u32,
    draws: u32,
    points: u32,
    omw: Option<f64>,
    ogw: Option<f64>,
    oomw: Option<f64>,
    is_self: bool,
}

fn game(g: Game) -> GameOut {
    GameOut {
        result: g.result.map(timtapper_events::GameResult::letter),
        went_first: g.went_first,
        chose_turn: g.chose_turn,
    }
}

fn source_key(source: Source) -> &'static str {
    source.key()
}

fn event_marks(marks: &std::collections::BTreeSet<EventField>) -> Vec<&'static str> {
    marks.iter().map(|f| f.key()).collect()
}

fn round_marks(marks: &std::collections::BTreeSet<RoundField>) -> Vec<String> {
    marks.iter().map(|f| f.key()).collect()
}

fn round(r: &Round) -> RoundOut<'_> {
    RoundOut {
        kind: r.kind.key(),
        opponent: r.opponent.as_ref().map(|l| l.code.as_str()),
        best_of: r.best_of,
        notes: &r.notes,
        games: r.games.iter().copied().map(game).collect(),
        source: source_key(r.source),
        table: r.table_no.as_deref(),
        opponent_name: r.opponent_name.as_deref(),
        opponent_member: r.opponent_member.as_deref(),
        user_set: round_marks(&r.user_set),
    }
}

fn standing((round, row): &(u32, StandingRow)) -> StandingOut<'_> {
    StandingOut {
        round: *round,
        position: row.position,
        rank: row.rank,
        player: &row.player_name,
        member: row.member.as_deref(),
        wins: row.wins,
        losses: row.losses,
        draws: row.draws,
        points: row.points,
        omw: row.omw,
        ogw: row.ogw,
        oomw: row.oomw,
        is_self: row.is_self,
    }
}

fn event<'a>(ev: &'a Event, standings: &'a [(u32, StandingRow)]) -> EventOut<'a> {
    EventOut {
        name: &ev.name,
        event_type: ev.event_type.key(),
        date: &ev.date,
        leader: ev.leader.as_ref().map(|l| l.code.as_str()),
        notes: &ev.notes,
        store: &ev.store,
        placement: ev.placement,
        players: ev.players,
        dropped: ev.dropped,
        finished: ev.finished,
        set: ev.set_code.as_deref(),
        rounds: ev.rounds.iter().map(round).collect(),
        source: source_key(ev.source),
        tcg_plus_event_id: ev.tcg_plus_event_id,
        refreshed_at: ev.refreshed_at.as_deref(),
        user_set: event_marks(&ev.user_set),
        standings: standings.iter().map(standing).collect(),
    }
}

/// The backup of `events`, stamped `exported` (an ISO 8601 UTC time to the second, e.g.
/// `2026-12-02T10:15:00+00:00`, as the Python app writes it). `standings` holds, per event id, each saved round's table
/// (`(round number, row)`); an event with none has no entry.
///
/// # Errors
/// [`serde_json::Error`] when the JSON can't be written (it always can: every value is text, a number or a flag).
pub fn export_backup(
    events: &[Event],
    standings: &BTreeMap<i64, Vec<(u32, StandingRow)>>,
    exported: &str,
) -> Result<Vec<u8>, serde_json::Error> {
    let none = Vec::new();
    let file = File {
        format: FORMAT,
        version: VERSION,
        exported,
        events: events
            .iter()
            .map(|ev| event(ev, standings.get(&ev.id).unwrap_or(&none)))
            .collect(),
    };
    let mut out = Vec::new();
    let mut writer = Serializer::with_formatter(&mut out, PrettyFormatter::with_indent(b" "));
    file.serialize(&mut writer)?;
    tracing::info!(count = events.len(), "exported events");
    Ok(out)
}
