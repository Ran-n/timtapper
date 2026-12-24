/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/08 13:11:01.243327
+ Revised: 	2026/12/25 00:04:27.499573
*/

//! Reading the sources for the texts they look up: every string literal passed to `t(…)`, `tf(…)`, `tr(…)`,
//! `translate(…)` or marked with `to_translate(…)`, and every call that passes something else, which must be one of the few
//! [`BY_NAME`] the checks account for.

use std::{collections::BTreeSet, path::Path};

/// The calls that look a text up, and the marker for a text passed by name.
const CALLS: [&str; 5] = ["t(", "tf(", "tr(", "translate(", "to_translate("];

/// What may be passed to a lookup instead of a literal, and why each is still checked.
pub const BY_NAME: [(&str, &str); 13] = [
    (
        "s",
        "a pass-through (`|s: &str| appearance.tr(s)`): its callers pass literals",
    ),
    ("english", "`Appearance::tr`, a pass-through"),
    ("key", "the share cards' `Context::t`, a pass-through"),
    ("label", "the mode and tab labels, written as `to_translate(\"…\")`"),
    ("word", "the translated theme names, written as `to_translate(\"…\")`"),
    (
        "fewer_label",
        "the simulator's stepper labels, written as `to_translate(\"…\")`",
    ),
    (
        "more_label",
        "the simulator's stepper labels, written as `to_translate(\"…\")`",
    ),
    ("match tab {", "the tab titles, written as `to_translate(\"…\")`"),
    ("color", "the card colours: the test adds `CARD_COLORS`"),
    (
        "UNCLEAR",
        "an unclear TCG+ answer's advice, written as `to_translate(\"…\")`",
    ),
    ("STAND_IN_NAME", "the stand-in leader: the test adds it"),
    ("type_texts(key", "the event types: the test adds every `EventType`"),
    (
        "&self.template",
        "the backup errors: `crates/model/backup/tests/translated.rs` walks them in every language",
    ),
];

/// The contents of every `.rs` file under `crates/` whose directories `skip` doesn't name.
fn rust_sources(skip: impl Fn(&str) -> bool) -> Vec<String> {
    let mut found = Vec::new();
    let mut dirs = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir)
            .expect("readable")
            .map(|e| e.expect("entry").path())
        {
            let name = entry.file_name().and_then(|n| n.to_str()).unwrap_or_default();
            if entry.is_dir() && !skip(name) {
                dirs.push(entry);
            } else if entry.extension().is_some_and(|e| e == "rs") {
                found.push(std::fs::read_to_string(&entry).expect("utf-8"));
            }
        }
    }
    found
}

/// The texts every crate's sources look up, and the arguments they pass by name.
pub fn sources() -> (BTreeSet<String>, BTreeSet<String>) {
    let (mut keys, mut by_name) = (BTreeSet::new(), BTreeSet::new());
    for source in rust_sources(|name| matches!(name, "target" | "locales" | "tests")) {
        let (found, named) = calls(&source);
        keys.extend(found);
        by_name.extend(named);
    }
    (keys, by_name)
}

/// The sources' text as one string, tests included: a text none of it quotes is dead.
pub fn quoted_text() -> String {
    rust_sources(|name| matches!(name, "target" | "locales")).concat()
}

/// What one lookup passes: a literal text, or the start of something else.
enum Argument {
    Literal(String),
    ByName(String),
}

/// In `source`: the first string argument of every lookup (a literal may start on the next line, as rustfmt puts a
/// long one), and the start of every argument that isn't a literal (definitions, `fn tr(`, left out).
pub fn calls(source: &str) -> (Vec<String>, Vec<String>) {
    let (mut literals, mut by_name) = (Vec::new(), Vec::new());
    for call in CALLS {
        for (at, _) in source.match_indices(call) {
            match argument(source, at, call) {
                Some(Argument::Literal(text)) => literals.push(text),
                Some(Argument::ByName(name)) => by_name.push(name),
                None => {}
            }
        }
    }
    (literals, by_name)
}

/// The argument of the `call` at `at` in `source`; `None` when it isn't a lookup (a longer name, a definition).
fn argument(source: &str, at: usize, call: &str) -> Option<Argument> {
    let before = source[..at].chars().next_back().unwrap_or(' ');
    if before.is_alphanumeric() || before == '_' || source[..at].ends_with("fn ") {
        return None;
    }
    let rest = source[at + call.len()..].trim_start();
    match rest.strip_prefix('"') {
        Some(literal) => literal
            .find('"')
            .map(|end| Argument::Literal(literal[..end].to_owned())),
        None => rest
            .find([',', ')'])
            .map(|end| Argument::ByName(rest[..end].trim().to_owned())),
    }
}

/// The arguments in `by_name` that aren't accounted for in [`BY_NAME`] (compared by their first line, exactly).
pub fn unaccounted(by_name: &BTreeSet<String>) -> Vec<&String> {
    by_name
        .iter()
        .filter(|arg| {
            let head = arg.lines().next().unwrap_or_default().trim();
            !head.is_empty() && !BY_NAME.iter().any(|(known, _)| head == *known)
        })
        .collect()
}
