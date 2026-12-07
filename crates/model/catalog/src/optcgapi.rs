/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:07.245578
+ Revised: 	2026/12/05 21:44:35.206545
*/

//! Reading optcgapi.com's card and set lists (a public, read-only card API), as `catalog/optcgapi.py` does. Only the
//! parsing lives here, so it is tested without a network; `timtapper-catalog-fetch` downloads.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::{LeaderRecord, clean_name, set_code_of};

/// The API's root.
pub const BASE_URL: &str = "https://optcgapi.com/api";
/// The two card lists leaders are read from: boosters, then starter decks.
pub const CARD_LISTS: [&str; 2] = ["allSetCards", "allSTCards"];
/// The small lists of every released booster and starter deck (a few KB, against MBs for the card lists), with the
/// field holding each one's id: a new id means a new set is out.
pub const SOURCE_LISTS: [(&str, &str); 2] = [("allSets", "set_id"), ("allDecks", "structure_deck_id")];
/// Seconds to wait for a list: the card lists run to MBs on a phone connection.
pub const LIST_TIMEOUT_SECS: u64 = 60;
/// Seconds to wait for one card image (a few hundred KB).
pub const IMAGE_TIMEOUT_SECS: u64 = 30;

const COLORS: [&str; 6] = ["Red", "Green", "Blue", "Purple", "Black", "Yellow"];

/// The URL of list `endpoint`.
#[must_use]
pub fn list_url(endpoint: &str) -> String {
    format!("{BASE_URL}/{endpoint}/")
}

/// The URL of card `code`'s image.
#[must_use]
pub fn image_url(code: &str) -> String {
    format!("https://optcgapi.com/media/static/Card_Images/{code}.jpg")
}

/// A card's text field; anything else the API sends there (null, a number) reads as empty.
fn text<'a>(card: &'a serde_json::Map<String, Value>, key: &str) -> &'a str {
    card.get(key).and_then(Value::as_str).unwrap_or("")
}

/// The unique leaders in `cards` (alternate arts and parallels collapsed onto the base print), sorted by code.
/// Entries that aren't objects, have a malformed code or no known colour are skipped and logged.
#[must_use]
pub fn parse_leaders(cards: &[Value]) -> Vec<LeaderRecord> {
    let mut leaders: BTreeMap<String, LeaderRecord> = BTreeMap::new();
    for card in cards {
        let Some(card) = card.as_object() else {
            tracing::warn!(entry = %card, "skipping a card entry that is not an object");
            continue;
        };
        if card.get("card_type").and_then(Value::as_str) != Some("Leader") {
            continue;
        }
        if let Some(record) = leader(card) {
            let base_print = card.get("card_image_id").and_then(Value::as_str) == Some(record.code.as_str());
            if base_print || !leaders.contains_key(&record.code) {
                leaders.insert(record.code.clone(), record);
            }
        }
    }
    leaders.into_values().collect()
}

fn leader(card: &serde_json::Map<String, Value>) -> Option<LeaderRecord> {
    let code = text(card, "card_set_id");
    let Some(set_code) = set_code_of(code) else {
        tracing::warn!(code, "skipping leader with malformed code");
        return None;
    };
    let colors: Vec<String> = text(card, "card_color")
        .split_whitespace()
        .filter(|c| COLORS.contains(c))
        .map(str::to_owned)
        .collect();
    if colors.is_empty() {
        tracing::warn!(code, "skipping leader with no recognised color");
        return None;
    }
    let name = Some(text(card, "card_name")).filter(|n| !n.is_empty()).unwrap_or(code);
    Some(LeaderRecord {
        code: code.to_owned(),
        name: clean_name(name),
        set_code: set_code.to_owned(),
        set_name: Some(text(card, "set_name"))
            .filter(|n| !n.is_empty())
            .map(str::to_owned),
        colors,
    })
}

/// The ids in one source list: each object's `key` field, text or a number.
#[must_use]
pub fn parse_sources(items: &[Value], key: &str) -> BTreeSet<String> {
    items
        .iter()
        .filter_map(|item| match item.get(key)? {
            Value::String(id) if !id.is_empty() => Some(id.clone()),
            Value::Number(id) => Some(id.to_string()),
            _ => None,
        })
        .collect()
}
