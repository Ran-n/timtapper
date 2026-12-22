/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 12:00:00.000000
+ Revised: 	2026/12/22 17:46:56.251433
*/

//! An imported event's short name: what tells the event apart in a list. TCG+'s series title repeats what the card
//! already shows (the game, the event type, the date, the set) and the list says the rest, so those are taken out, as
//! whole words, case-insensitively; what is left keeps TCG+'s own capitals ("Regional Madrid December 2026" gives
//! "Madrid"). Nothing left: the store's name, else the type's own words from the title.

use crate::map::non_blank;
use crate::title::matched_phrase;

/// The card game's names as TCG+ writes them, longest first (so "ONE PIECE CARD GAME" goes whole).
const GAME: [&str; 5] = ["one piece card game", "one piece", "card game", "opcg", "op"];
/// Event types that are named in full in titles, beyond the rules' own phrases.
const TYPE: [&str; 1] = ["heroines battle"];
/// Words that say nothing about the event itself.
const FILLER: [&str; 2] = ["for stores", "event"];
/// Region and language tags TCG+ puts in brackets.
const REGIONS: [&str; 4] = ["europe", "eu", "en", "eng"];
/// Set-code prefixes (`OP-18`, `ST-31`, `EB-05`, `PRB-01`, `LD-01`, and the season code `CS26-27`).
const SET_PREFIXES: [&str; 6] = ["OP", "ST", "EB", "PRB", "LD", "CS"];
/// The month names and their abbreviations, in English.
const MONTHS: [&str; 24] = [
    "jan",
    "january",
    "feb",
    "february",
    "mar",
    "march",
    "apr",
    "april",
    "may",
    "jun",
    "june",
    "jul",
    "july",
    "aug",
    "august",
    "sep",
    "sept",
    "september",
    "oct",
    "october",
    "nov",
    "november",
    "dec",
    "december",
];
/// The characters that split a title into words: brackets, separators and zero-width spaces. A dash or a slash stays
/// inside its word (a set code, a date range).
const SPLITS: [char; 14] = [
    '[', ']', '(', ')', '【', '】', '|', '~', '&', '·', ',', ';', ':', '\u{200B}',
];

/// The short name of an event from its series title and store (TCG+'s organiser), or `None` when neither says anything.
#[must_use]
pub fn short_name(series_title: Option<&str>, organizer: Option<&str>) -> Option<String> {
    let title = series_title.unwrap_or_default();
    let all = words(title);
    let left = leftover(title, all.clone());
    if left.chars().filter(|c| c.is_alphabetic()).count() >= 3 {
        return Some(left);
    }
    non_blank(organizer)
        .or_else(|| type_words(&all, title))
        .or_else(|| non_blank(Some(&all.join(" "))))
}

/// The title's words: split at spaces and the characters of `SPLITS`, the empty ones and the punctuation-only ones gone.
fn words(title: &str) -> Vec<String> {
    title
        .split(|c: char| c.is_whitespace() || SPLITS.contains(&c))
        .map(str::trim)
        .filter(|word| word.chars().any(char::is_alphanumeric))
        .map(str::to_owned)
        .collect()
}

/// What is left of the words once the game, the type, the filler, the regions, the dates, the set codes and the
/// ordinal noise are taken out.
fn leftover(title: &str, mut rest: Vec<String>) -> String {
    let mut phrases: Vec<&str> = Vec::new();
    phrases.extend(GAME);
    phrases.extend(TYPE);
    // the type first: its phrase may end in a word the filler would take out ("Release Event")
    phrases.extend(matched_phrase(title));
    phrases.extend(FILLER);
    phrases.extend(REGIONS);
    for phrase in phrases {
        rest = without(&rest, phrase);
    }
    drop_seasons(rest)
        .into_iter()
        .filter(|word| !is_noise(word))
        .collect::<Vec<_>>()
        .join(" ")
}

/// How many words, from `at`, spell `phrase`; `None` when they don't.
fn phrase_len(words: &[String], at: usize, phrase: &str) -> Option<usize> {
    let parts: Vec<&str> = phrase.split(' ').collect();
    if at + parts.len() > words.len() {
        return None;
    }
    let spelt = parts.iter().enumerate().all(|(i, part)| {
        let word = words[at + i].to_lowercase();
        word == *part || (i + 1 == parts.len() && word.strip_suffix('s') == Some(*part))
    });
    spelt.then_some(parts.len())
}

/// The title's own words for its type (the phrase the rules matched, in the title's capitals).
fn type_words(all: &[String], title: &str) -> Option<String> {
    let phrase = matched_phrase(title)?;
    (0..all.len()).find_map(|at| phrase_len(all, at, phrase).map(|len| all[at..at + len].join(" ")))
}

/// "Season" with its number (`Season 2`) goes as one.
fn drop_seasons(words: Vec<String>) -> Vec<String> {
    let mut kept = Vec::with_capacity(words.len());
    let mut words = words.into_iter().peekable();
    while let Some(word) = words.next() {
        if word.eq_ignore_ascii_case("season") && words.peek().is_some_and(|next| is_number(next)) {
            words.next();
        } else {
            kept.push(word);
        }
    }
    kept
}

/// A word that is only the card's, the date's or the numbering's: a date, a set code, `Vol.N`, `#N`.
fn is_noise(word: &str) -> bool {
    is_date(word) || is_set_code(word) || word.to_lowercase().starts_with("vol.") || word.starts_with('#')
}

/// A date word: months, years, day and month numbers, joined by a dash or a slash (`September-October`, `12/20`).
fn is_date(word: &str) -> bool {
    word.split(['-', '/']).all(|part| is_month(part) || is_number(part))
}

fn is_month(part: &str) -> bool {
    let lower = part.trim_end_matches('.').to_lowercase();
    MONTHS.contains(&lower.as_str())
}

/// A number of up to four digits (a year, a day, a month, the numbers of a season).
fn is_number(part: &str) -> bool {
    !part.is_empty() && part.len() <= 4 && part.chars().all(|c| c.is_ascii_digit())
}

/// A set code: a set prefix, an optional dash, then digits (and dashes, for a season range).
fn is_set_code(word: &str) -> bool {
    let upper = word.to_ascii_uppercase();
    SET_PREFIXES.iter().any(|prefix| {
        upper.strip_prefix(prefix).is_some_and(|rest| {
            let rest = rest.strip_prefix('-').unwrap_or(rest);
            !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit() || c == '-')
        })
    })
}

/// The words `phrase` takes out, wherever it stands (case-insensitively; its last word may take an `s`).
fn without(words: &[String], phrase: &str) -> Vec<String> {
    let mut kept = Vec::with_capacity(words.len());
    let mut at = 0;
    while at < words.len() {
        if let Some(len) = phrase_len(words, at, phrase) {
            at += len;
        } else {
            kept.push(words[at].clone());
            at += 1;
        }
    }
    kept
}
