/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:35:24.215315
+ Revised: 	2026/12/15 12:49:58.400424
*/

//! A whole backup file and its events.

use serde_json::{Map, Value};
use timtapper_events::EventType;

use crate::error::{At, BackupError};
use crate::fields::{CodeRule, Need};
use crate::round::{BackupRound, parse_round};
use crate::{
    CARD_CODE_MAX, EVENT_NAME_MAX, FORMAT, READABLE_VERSIONS, SET_CODE_MAX, fields, is_card_code, is_set_code,
};

/// Event types since dropped, and what they restore as.
const LEGACY_EVENT_TYPES: [(&str, &str); 1] = [("online", "other")];

/// An event as the backup holds it, validated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupEvent {
    /// Its name, trimmed.
    pub name: String,
    /// Its tier.
    pub event_type: EventType,
    /// `YYYY-MM-DD`.
    pub date: String,
    /// Your leader's code.
    pub leader: Option<String>,
    /// Free text.
    pub notes: String,
    /// Where you finished.
    pub placement: Option<u32>,
    /// How many entered.
    pub players: Option<u32>,
    /// You left before it ended.
    pub dropped: bool,
    /// The set code it was played in.
    pub set: Option<String>,
    /// Its rounds, in order.
    pub rounds: Vec<BackupRound>,
}

/// The largest backup file read: a whole career's events run to a few megabytes, so a file this size is no backup.
pub const MAX_BYTES: usize = 50 << 20;

/// The most rounds an event may have in a file: a Swiss event with a top cut is a few dozen at most; a file claiming
/// thousands is refused rather than stored.
pub const MAX_ROUNDS: usize = 64;

/// The size check: a file over [`MAX_BYTES`] is not read at all.
fn check_size(data: &[u8]) -> Result<(), BackupError> {
    if data.len() > MAX_BYTES {
        return Err(BackupError::with(
            "the backup file is larger than {megabytes} MB, so it is not read",
            &[("megabytes", &(MAX_BYTES >> 20).to_string())],
        ));
    }
    Ok(())
}

/// Validate a backup file and return its events.
///
/// # Errors
/// [`BackupError`] saying which event, round or game is wrong, that the file is larger than [`MAX_BYTES`], or that
/// it is no backup this app reads.
pub fn parse_backup(data: &[u8]) -> Result<Vec<BackupEvent>, BackupError> {
    check_size(data)?;
    let payload: Value = serde_json::from_slice(data)
        .map_err(|e| BackupError::with("not a JSON file: {error}", &[("error", &e.to_string())]))?;
    let Value::Object(payload) = payload else {
        return Err(BackupError::new("not a timtapper backup"));
    };
    if payload.get("format").and_then(Value::as_str) != Some(FORMAT) {
        return Err(BackupError::new("not a timtapper backup"));
    }
    let version = payload
        .get("version")
        .and_then(Value::as_u64)
        .filter(|v| READABLE_VERSIONS.contains(v));
    let Some(version) = version else {
        let shown = payload.get("version").map_or("None".into(), Value::to_string);
        return Err(BackupError::with(
            "unsupported backup version {version!r}",
            &[("version!r", &shown)],
        ));
    };
    let Some(Value::Array(events)) = payload.get("events") else {
        return Err(BackupError::new("the events are not a list"));
    };
    (1..)
        .zip(events)
        .map(|(i, ev)| {
            parse_event(
                ev,
                At {
                    event: i,
                    ..At::default()
                },
                version,
            )
        })
        .collect()
}

fn parse_event(value: &Value, at: At, version: u64) -> Result<BackupEvent, BackupError> {
    let Value::Object(ev) = value else {
        return Err(at.fail("expected an object", &[]));
    };
    let rounds = parse_rounds(ev, at, version)?;
    let (placement, players) = standing(ev, at)?;
    let name = name(ev, at)?;
    Ok(BackupEvent {
        name,
        event_type: event_type(ev.get("event_type"), at)?,
        date: date(ev.get("date"), at)?,
        leader: fields::code(
            ev.get("leader"),
            at,
            "the leader must be a leader code",
            CodeRule {
                valid: is_card_code,
                need: Need::Optional,
                max: CARD_CODE_MAX,
                too_long: "the leader code is longer than {max} characters",
            },
        )?,
        notes: fields::text(ev.get("notes"), at, "the notes", Need::Optional)?,
        placement,
        players,
        dropped: fields::opt_bool(ev.get("dropped"), at, "dropped")?.unwrap_or(false),
        set: fields::code(
            ev.get("set"),
            at,
            "the set must be a set code",
            CodeRule {
                valid: is_set_code,
                need: Need::Optional,
                max: SET_CODE_MAX,
                too_long: "the set code is longer than {max} characters",
            },
        )?,
        rounds,
    })
}

/// The placement and player count, each a whole number or absent, the placement within the field.
fn standing(ev: &Map<String, Value>, at: At) -> Result<(Option<u32>, Option<u32>), BackupError> {
    let placement = fields::opt_count(ev.get("placement"), at, "the placement")?;
    let players = fields::opt_count(ev.get("players"), at, "the players")?;
    if let (Some(place), Some(field)) = (placement, players)
        && place > field
    {
        return Err(at.fail(
            "placement {placement} is past the {players} players",
            &[("placement", &place.to_string()), ("players", &field.to_string())],
        ));
    }
    Ok((placement, players))
}

/// The name, trimmed, at most [`EVENT_NAME_MAX`] characters.
fn name(ev: &Map<String, Value>, at: At) -> Result<String, BackupError> {
    let name = fields::text(ev.get("name"), at, "the name", Need::Required)?
        .trim()
        .to_owned();
    if name.chars().count() > EVENT_NAME_MAX {
        return Err(at.fail(
            "the name is longer than {max} characters",
            &[("max", &EVENT_NAME_MAX.to_string())],
        ));
    }
    Ok(name)
}

fn parse_rounds(ev: &Map<String, Value>, at: At, version: u64) -> Result<Vec<BackupRound>, BackupError> {
    match ev.get("rounds") {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::Array(rounds)) if rounds.len() > MAX_ROUNDS => {
            Err(at.fail("has more than {max} rounds", &[("max", &MAX_ROUNDS.to_string())]))
        }
        Some(Value::Array(rounds)) => (1..)
            .zip(rounds)
            .map(|(j, r)| parse_round(r, At { round: Some(j), ..at }, version))
            .collect(),
        Some(_) => Err(at.fail("the rounds are not a list", &[])),
    }
}

fn event_type(value: Option<&Value>, at: At) -> Result<EventType, BackupError> {
    let raw = value.and_then(Value::as_str).unwrap_or_default();
    let key = LEGACY_EVENT_TYPES
        .iter()
        .find(|(old, _)| *old == raw)
        .map_or(raw, |(_, new)| new);
    EventType::from_key(key).ok_or_else(|| {
        at.fail(
            "unknown event type {value!r}",
            &[("value!r", &value.map_or("None".into(), fields::shown))],
        )
    })
}

/// An ISO date: four-digit year, month and day that exist.
fn date(value: Option<&Value>, at: At) -> Result<String, BackupError> {
    let raw = value.and_then(Value::as_str).unwrap_or_default();
    if timtapper_events::is_iso_date(raw) {
        Ok(raw.to_owned())
    } else {
        Err(at.fail(
            "invalid date {value!r}",
            &[("value!r", &value.map_or("None".into(), fields::shown))],
        ))
    }
}
