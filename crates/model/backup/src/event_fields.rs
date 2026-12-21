/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:27:35.395420
+ Revised: 	2026/12/21 14:27:35.395420
*/

//! The fields of an event that are read and checked one at a time: its placement and player count, its name, its
//! tier and its date. Each refuses a value with the sentence that names its place in the file.

use serde_json::{Map, Value};
use timtapper_events::EventType;

use crate::EVENT_NAME_MAX;
use crate::error::{At, BackupError};
use crate::fields::{self, Need};

/// Event types since dropped, and what they restore as.
pub(crate) const LEGACY_EVENT_TYPES: [(&str, &str); 1] = [("online", "other")];

/// The placement and player count, each a whole number or absent, the placement within the field.
pub(crate) fn standing(ev: &Map<String, Value>, at: At) -> Result<(Option<u32>, Option<u32>), BackupError> {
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
pub(crate) fn name(ev: &Map<String, Value>, at: At) -> Result<String, BackupError> {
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

pub(crate) fn event_type(value: Option<&Value>, at: At) -> Result<EventType, BackupError> {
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
pub(crate) fn date(value: Option<&Value>, at: At) -> Result<String, BackupError> {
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
