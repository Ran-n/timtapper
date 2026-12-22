/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:27:36.088670
+ Revised: 	2026/12/22 17:46:25.338092
*/

//! The Bandai TCG+ fields of a version 4 backup: where an event or round came from, which of its fields the person
//! changed, and each round's standings table. Older files have none of them: they read as typed by hand, unmarked,
//! without standings. Names and membership numbers are personal data: no message echoes them.

use std::collections::BTreeSet;

use serde_json::{Map, Value};
use timtapper_events::{EventField, RoundField, Source, StandingRow};

use crate::error::{At, BackupError};
use crate::fields;

/// A standings row as the backup holds it: the round it was saved for, and the row.
#[derive(Debug, Clone, PartialEq)]
pub struct BackupStanding {
    /// The round the table was saved after, from 1.
    pub round_no: u32,
    /// The player's row.
    pub row: StandingRow,
}

/// An event's TCG+ fields, validated.
#[derive(Debug, Clone, PartialEq)]
pub struct EventOrigin {
    /// Typed by hand, or gathered from TCG+.
    pub source: Source,
    /// TCG+'s id of the event.
    pub tcg_plus_event_id: Option<i64>,
    /// When it was last gathered.
    pub refreshed_at: Option<String>,
    /// The fields the person changed after it came from TCG+.
    pub user_set: BTreeSet<EventField>,
    /// The standings tables saved for it.
    pub standings: Vec<BackupStanding>,
}

/// A round's TCG+ fields, validated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoundOrigin {
    /// Typed by hand, or gathered from TCG+.
    pub source: Source,
    /// The table it was played at.
    pub table_no: Option<String>,
    /// The opponent's name (personal data).
    pub opponent_name: Option<String>,
    /// The opponent's membership number (personal data).
    pub opponent_member: Option<String>,
    /// The fields the person changed after it came from TCG+.
    pub user_set: BTreeSet<RoundField>,
}

/// The event's TCG+ fields; every one is optional, and a manual event has none.
pub(crate) fn event_origin(ev: &Map<String, Value>, at: At) -> Result<EventOrigin, BackupError> {
    let source = source(ev.get("source"), at)?;
    let tcg_plus_event_id = tcg_id(ev.get("tcg_plus_event_id"), at)?;
    if source == Source::TcgPlus && tcg_plus_event_id.is_none() {
        return Err(at.fail("gathered from TCG+ but with no TCG+ id", &[]));
    }
    Ok(EventOrigin {
        source,
        tcg_plus_event_id,
        refreshed_at: opt_text(ev.get("refreshed_at"), at)?,
        user_set: marks(ev.get("user_set"), at, EventField::from_key)?,
        standings: standings(ev.get("standings"), at)?,
    })
}

/// The round's TCG+ fields; every one is optional, and a manual round has none.
pub(crate) fn round_origin(r: &Map<String, Value>, at: At) -> Result<RoundOrigin, BackupError> {
    Ok(RoundOrigin {
        source: source(r.get("source"), at)?,
        table_no: opt_text(r.get("table"), at)?,
        opponent_name: opt_text(r.get("opponent_name"), at)?,
        opponent_member: opt_text(r.get("opponent_member"), at)?,
        user_set: round_marks(r.get("user_set"), at)?,
    })
}

/// A round's marked fields. A version 4 file's `games` mark (the dice, from 2.6.0, when TCG+ gave every result) is the
/// turn order of each game, as the 2.6.0 database migration makes it.
fn round_marks(value: Option<&Value>, at: At) -> Result<BTreeSet<RoundField>, BackupError> {
    let mut set = BTreeSet::new();
    for key in marks(value, at, |key: &str| Some(key.to_owned()))? {
        if key == "games" {
            set.extend([1, 2, 3].map(RoundField::TurnOrder));
        } else {
            let field = RoundField::from_key(&key)
                .ok_or_else(|| at.fail("unknown marked field {value!r}", &[("value!r", &key)]))?;
            set.insert(field);
        }
    }
    Ok(set)
}

fn source(value: Option<&Value>, at: At) -> Result<Source, BackupError> {
    let key = match value {
        None | Some(Value::Null) => return Ok(Source::Manual),
        Some(Value::String(key)) => key.as_str(),
        Some(_) => "",
    };
    Source::from_key(key).ok_or_else(|| {
        at.fail(
            "unknown source {value!r}",
            &[("value!r", &fields::shown(value.unwrap_or(&Value::Null)))],
        )
    })
}

/// TCG+'s id of an event: a whole number above zero, or absent.
fn tcg_id(value: Option<&Value>, at: At) -> Result<Option<i64>, BackupError> {
    match value {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Number(n)) => match n.as_i64().filter(|id| *id > 0) {
            Some(id) => Ok(Some(id)),
            None => Err(at.fail("the TCG+ id must be a whole number above 0", &[])),
        },
        Some(_) => Err(at.fail("the TCG+ id must be a whole number above 0", &[])),
    }
}

/// Text, or absent or `null`.
fn opt_text(value: Option<&Value>, at: At) -> Result<Option<String>, BackupError> {
    match value {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => Ok(Some(s.clone())),
        Some(_) => Err(at.fail("a TCG+ text field must be text or null", &[])),
    }
}

/// A list of field keys the person changed; a key no field has is an error.
fn marks<F: Ord>(value: Option<&Value>, at: At, parse: fn(&str) -> Option<F>) -> Result<BTreeSet<F>, BackupError> {
    let items = match value {
        None | Some(Value::Null) => return Ok(BTreeSet::new()),
        Some(Value::Array(items)) => items,
        Some(_) => return Err(at.fail("the marked fields are not a list", &[])),
    };
    items
        .iter()
        .map(|item| {
            let key = item.as_str().unwrap_or_default();
            parse(key).ok_or_else(|| at.fail("unknown marked field {value!r}", &[("value!r", &fields::shown(item))]))
        })
        .collect()
}

/// The standings tables saved for an event: a list, each row numbered by its round and position, no position twice.
fn standings(value: Option<&Value>, at: At) -> Result<Vec<BackupStanding>, BackupError> {
    let rows = match value {
        None | Some(Value::Null) => return Ok(Vec::new()),
        Some(Value::Array(rows)) => rows,
        Some(_) => return Err(at.fail("the standings are not a list", &[])),
    };
    let mut seen = BTreeSet::new();
    let mut out = Vec::with_capacity(rows.len());
    for (i, item) in (1..).zip(rows) {
        let row = standing(item, at, i)?;
        if !seen.insert((row.round_no, row.row.position)) {
            return Err(at.fail("a standing repeats its round and position", &[]));
        }
        out.push(row);
    }
    Ok(out)
}

/// One standings row. `index` is its place in the list, for the message (the row's own numbers may be missing).
fn standing(value: &Value, at: At, index: usize) -> Result<BackupStanding, BackupError> {
    let Value::Object(s) = value else {
        return Err(at.fail("standing {index} is not an object", &[("index", &index.to_string())]));
    };
    let count = |key: &str, min: u32| whole(s.get(key), at, key, min);
    let omw = percent(s.get("omw"), at, "omw")?;
    let row = StandingRow {
        position: count("position", 1)?,
        rank: count("rank", 1)?,
        player_name: opt_text(s.get("player"), at)?.unwrap_or_default(),
        member: opt_text(s.get("member"), at)?,
        wins: count("wins", 0)?,
        losses: count("losses", 0)?,
        draws: count("draws", 0)?,
        points: count("points", 0)?,
        omw,
        ogw: percent(s.get("ogw"), at, "ogw")?,
        oomw: percent(s.get("oomw"), at, "oomw")?,
        is_self: fields::opt_bool(s.get("is_self"), at, "is_self")?.unwrap_or(false),
    };
    Ok(BackupStanding {
        round_no: count("round", 1)?,
        row,
    })
}

/// A whole number from `min` up to the database's count bound, for a standings count.
fn whole(value: Option<&Value>, at: At, key: &str, min: u32) -> Result<u32, BackupError> {
    value
        .and_then(Value::as_u64)
        .and_then(|n| u32::try_from(n).ok())
        .filter(|n| *n >= min && *n <= timtapper_events::COUNT_MAX.max(min))
        .ok_or_else(|| at.fail("standings field {key} is not a whole number in range", &[("key", key)]))
}

/// A percentage from 0 to 100, or absent.
fn percent(value: Option<&Value>, at: At, key: &str) -> Result<Option<f64>, BackupError> {
    match value {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v
            .as_f64()
            .filter(|p| (0.0..=100.0).contains(p))
            .map(Some)
            .ok_or_else(|| at.fail("standings field {key} is not a percentage", &[("key", key)])),
    }
}
