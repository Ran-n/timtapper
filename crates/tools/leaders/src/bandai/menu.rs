/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:53:29.430032
+ Revised: 	2026/12/22 20:16:49.135461
*/

//! The set menu of Bandai's card list: each set's id, kind, code and title, the newest sets the job reads, and the
//! names the official list keeps them under.

use super::{SET_URL, plain};

const KINDS: [&str; 2] = ["BOOSTER PACK", "STARTER DECK"];
const OPTION_START: &str = "<option value=\"";

/// One set in the menu: its site id, its kind, its code (`ST-38`) and its title.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetOption {
    /// The id the set's page is asked by (`569038`).
    pub id: String,
    /// The kind as the menu writes it (`STARTER DECK`).
    pub kind: String,
    /// The set's code (`ST-38`, `OP-18`).
    pub code: String,
    /// The set's title as the menu writes it.
    pub title: String,
}

impl SetOption {
    /// The URL of this set's page.
    #[must_use]
    pub fn url(&self) -> String {
        format!("{SET_URL}{}", self.id)
    }

    /// The set's name as the official list keeps it, e.g. `Starter Deck ST-38: Baroque Works`.
    #[must_use]
    pub fn set_name(&self) -> String {
        format!("{} {}: {}", tidy(&self.kind), self.code, tidy(&self.title))
    }
}

/// The newest `per_kind` sets of each kind in `KINDS` (the boosters and the starter decks). The menu lists each kind
/// newest first and puts all the boosters before the starter decks, so each kind is taken on its own.
#[must_use]
pub fn newest(options: &[SetOption], per_kind: usize) -> Vec<&SetOption> {
    KINDS
        .iter()
        .flat_map(|kind| options.iter().filter(move |option| option.kind == *kind).take(per_kind))
        .collect()
}

/// Every set in the page's menu, in the menu's order. Entries that aren't sets (`Promotion card`, which has no
/// `[code]`) are left out; a set whose label is cut short is an error.
///
/// # Errors
/// The page has no set in its menu, or a set's label has no kind, title or code.
pub fn set_options(page: &str) -> Result<Vec<SetOption>, String> {
    let mut options = Vec::new();
    for (id, label) in option_entries(page)? {
        let is_set = !id.is_empty() && id.chars().all(|c| c.is_ascii_digit()) && plain(&label).contains('[');
        if is_set {
            options.push(parse_option(&id, &label)?);
        }
    }
    if options.is_empty() {
        return Err("no set in the menu: not a card list page".into());
    }
    Ok(options)
}

/// The `(value, label)` of every `<option value="...">...</option>`, in the page's order.
fn option_entries(page: &str) -> Result<Vec<(String, String)>, String> {
    let mut entries = Vec::new();
    let mut rest = page;
    while let Some(start) = rest.find(OPTION_START) {
        let after = &rest[start + OPTION_START.len()..];
        let (value, body) = after
            .split_once('"')
            .and_then(|(value, tail)| tail.split_once('>').map(|(_, body)| (value, body)))
            .ok_or("a menu entry is cut off")?;
        let (label, tail) = body.split_once("</option>").ok_or("a menu entry isn't closed")?;
        entries.push((value.to_owned(), label.to_owned()));
        rest = tail;
    }
    Ok(entries)
}

/// `label` (`BOOSTER PACK <br class="spInline">-THE DOMINANCE OF GOD- [OP-18]`) as a set.
fn parse_option(id: &str, label: &str) -> Result<SetOption, String> {
    let text = plain(label);
    let bad = || format!("set {id}: its menu label has no kind, title or code");
    let (before, code) = text.rsplit_once('[').ok_or_else(bad)?;
    let code = code.trim_end_matches(']').trim();
    let before = before.trim();
    let (kind, rest) = before.split_once('-').ok_or_else(bad)?;
    let title = rest.rsplit_once('-').map_or(rest, |(title, _)| title).trim();
    if kind.trim().is_empty() || title.is_empty() || code.is_empty() {
        return Err(bad());
    }
    Ok(SetOption {
        id: id.to_owned(),
        kind: kind.trim().to_owned(),
        code: code.to_owned(),
        title: title.to_owned(),
    })
}

/// Words written in capitals (`BAROQUE WORKS`) as `Baroque Works`; mixed-case words stay as they are.
fn tidy(text: &str) -> String {
    text.split_whitespace()
        .map(|word| {
            if word == word.to_uppercase() {
                let mut chars = word.chars();
                chars
                    .next()
                    .map(|first| first.to_uppercase().chain(chars.flat_map(char::to_lowercase)).collect())
                    .unwrap_or_default()
            } else {
                word.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}
