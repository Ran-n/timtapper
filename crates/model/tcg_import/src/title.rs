/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 15:01:12.605006
+ Revised: 	2026/12/22 17:46:54.748691
*/

//! The event type a TCG+ series title stands for (TODO 46, step 5): the first rule the title matches, in the order
//! listed, case-insensitively, each pattern starting a word.

use timtapper_events::EventType;

/// The type a title that matches no rule gets.
const OTHER: &str = "other";

/// The rules, in order: a pattern and the stored key of the type it means.
const RULES: [(&str, &str); 20] = [
    ("regional", "regional"),
    ("national", "national"),
    ("world", "worlds"),
    ("store championship", "store_championship"),
    ("store treasure cup", "store_treasure_cup"),
    ("treasure cup", "treasure_cup"),
    ("extra grand battle", "extra_battle"),
    ("flagship", "flagship"),
    ("heroines", "heroines_battle"),
    ("2on2", "team"),
    ("3on3", "team"),
    ("team battle", "team"),
    ("pirates party", "pirates_party"),
    ("sealed", "sealed"),
    ("release event", "release"),
    ("store tournament", "locals"),
    ("instant event", "locals"),
    ("beginners deck party", "locals"),
    ("set sail", "locals"),
    ("anniversary tournament", "locals"),
];

/// Whether `pattern` occurs in `title` at the start of a word (not inside "international" for "national").
fn starts_a_word(title: &str, pattern: &str) -> bool {
    title.match_indices(pattern).any(|(at, _)| {
        title[..at]
            .chars()
            .last()
            .is_none_or(|before| !before.is_alphanumeric())
    })
}

/// The rule phrase (in the rules' lowercase) the title matches first, when one does.
#[must_use]
pub(crate) fn matched_phrase(title: &str) -> Option<&'static str> {
    let lower = title.trim().to_lowercase();
    RULES
        .iter()
        .map(|(pattern, _)| *pattern)
        .find(|pattern| starts_a_word(&lower, pattern))
}

/// The stored key of the type `title` stands for; `other` for a blank title or one no rule matches.
#[must_use]
pub fn type_key_of(title: Option<&str>) -> &'static str {
    let lower = title.unwrap_or_default().trim().to_lowercase();
    RULES
        .iter()
        .find(|(pattern, _)| starts_a_word(&lower, pattern))
        .map_or(OTHER, |(_, key)| key)
}

/// The event type a series title stands for.
///
/// # Panics
/// Never: every rule's key is an event type (a test checks each one).
#[must_use]
pub fn event_type_of(title: Option<&str>) -> EventType {
    let key = type_key_of(title);
    // every key in RULES and OTHER is an event type (a test checks each one)
    EventType::from_key(key)
        .or_else(|| EventType::from_key(OTHER))
        .expect("every rule's key is an event type")
}
