/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:35:24.215315
+ Revised: 	2026/12/22 19:47:44.756862
*/

//! A whole backup file and its events.

use serde_json::{Map, Value};
use timtapper_events::EventType;

use crate::EventOrigin;
use crate::error::{At, BackupError};
use crate::event_fields::{date, event_type, name, standing};
use crate::fields::{CodeRule, Need};
use crate::round::{BackupRound, parse_round};
use crate::{
    BACKUP_ROUNDS_MAX, CARD_CODE_MAX, FORMAT, READABLE_VERSIONS, SET_CODE_MAX, fields, is_card_code, is_set_code,
};

/// An event as the backup holds it, validated.
#[derive(Debug, Clone, PartialEq)]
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
    /// Where it was held (version 5; older files: empty).
    pub store: String,
    /// Where you finished.
    pub placement: Option<u32>,
    /// How many entered.
    pub players: Option<u32>,
    /// You left before it ended.
    pub dropped: bool,
    /// Finished, as a version 5 file says; `None` for an older file, whose finished state is read from its date when
    /// it is restored.
    pub finished: Option<bool>,
    /// The set code it was played in.
    pub set: Option<String>,
    /// Its rounds, in order.
    pub rounds: Vec<BackupRound>,
    /// Where it came from and what the person changed since (version 4; older files: typed by hand).
    pub origin: EventOrigin,
}

/// The largest backup file read: a whole career's events run to a few megabytes, so a file this size is no backup.
pub const MAX_BYTES: usize = 50 << 20;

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
    let parsed = parse_events(events, version)?;
    check_tcg_ids(&parsed)?;
    Ok(parsed)
}

fn parse_events(events: &[Value], version: u64) -> Result<Vec<BackupEvent>, BackupError> {
    (1..)
        .zip(events)
        .map(|(i, ev)| {
            let at = At {
                event: i,
                ..At::default()
            };
            parse_event(ev, at, version)
        })
        .collect()
}

/// No TCG+ event id may be listed twice: the file would restore two events for one TCG+ event.
fn check_tcg_ids(events: &[BackupEvent]) -> Result<(), BackupError> {
    let mut seen = std::collections::BTreeSet::new();
    for (i, ev) in (1..).zip(events) {
        if let Some(id) = ev.origin.tcg_plus_event_id
            && !seen.insert(id)
        {
            return Err(At {
                event: i,
                ..At::default()
            }
            .fail("its TCG+ event is listed twice in the file", &[]));
        }
    }
    Ok(())
}

/// The set code of a backup event, optional.
fn set_code(ev: &Map<String, Value>, at: At) -> Result<Option<String>, BackupError> {
    fields::code(
        ev.get("set"),
        at,
        "the set must be a set code",
        CodeRule {
            valid: is_set_code,
            need: Need::Optional,
            max: SET_CODE_MAX,
            too_long: "the set code is longer than {max} characters",
        },
    )
}

fn parse_event(value: &Value, at: At, version: u64) -> Result<BackupEvent, BackupError> {
    let Value::Object(ev) = value else {
        return Err(at.fail("expected an object", &[]));
    };
    let rounds = parse_rounds(ev, at, version)?;
    let (placement, players) = standing(ev, at)?;
    let date = date(ev.get("date"), at)?;
    let store = fields::text(ev.get("store"), at, "the store", Need::Optional)?;
    Ok(BackupEvent {
        name: name(ev, at)?,
        event_type: event_type(ev.get("event_type"), at)?,
        finished: fields::opt_bool(ev.get("finished"), at, "finished")?,
        date,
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
        store,
        placement,
        players,
        dropped: fields::opt_bool(ev.get("dropped"), at, "dropped")?.unwrap_or(false),
        set: set_code(ev, at)?,
        rounds,
        origin: crate::tcg::event_origin(ev, at)?,
    })
}

fn parse_rounds(ev: &Map<String, Value>, at: At, version: u64) -> Result<Vec<BackupRound>, BackupError> {
    match ev.get("rounds") {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::Array(rounds)) if rounds.len() > BACKUP_ROUNDS_MAX => {
            Err(at.fail("has more than {max} rounds", &[("max", &BACKUP_ROUNDS_MAX.to_string())]))
        }
        Some(Value::Array(rounds)) => (1..)
            .zip(rounds)
            .map(|(j, r)| parse_round(r, At { round: Some(j), ..at }, version))
            .collect(),
        Some(_) => Err(at.fail("the rounds are not a list", &[])),
    }
}
