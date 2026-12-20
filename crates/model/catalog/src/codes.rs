/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:05.581334
+ Revised: 	2026/12/20 17:15:14.641686
*/

//! Card and set codes, and the bare character name a card list gives with print suffixes. Hand-written matchers for
//! the Python app's patterns (`catalog/optcgapi.py`): `[A-Z]+\d*` for a set, `([A-Z]+\d*)-\d+` for a card.

/// `value` is shaped like a set code: capital letters, then digits or none (`"OP16"`, `"PRB01"`, `"P"`).
#[must_use]
pub fn is_set_code(value: &str) -> bool {
    let letters = value.bytes().take_while(u8::is_ascii_uppercase).count();
    letters > 0 && value.bytes().skip(letters).all(|b| b.is_ascii_digit())
}

/// `value` is shaped like a card code (`"OP01-001"`): safe in a file name or a URL.
#[must_use]
pub fn is_card_code(value: &str) -> bool {
    set_code_of(value).is_some()
}

/// The set code of card code `card` (`"OP01"` for `"OP01-001"`), `None` for anything not shaped like a card code.
#[must_use]
pub fn set_code_of(card: &str) -> Option<&str> {
    let (set, number) = card.split_once('-')?;
    let digits = !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit());
    (digits && is_set_code(set)).then_some(set)
}

/// The bare character name: `"Monkey.D.Luffy (003)"`, `"Sanji (PRB01-001)"`, `"Trafalgar Law - OP14-001"` and
/// `"… (Parallel)"` all lose their suffixes, as many as there are. A bracket right after a word is part of the name:
/// `"Mr.0(Crocodile)"`.
#[must_use]
pub fn clean_name(raw: &str) -> String {
    let mut name = raw.trim();
    while let Some(shorter) = without_bracket(name).or_else(|| without_code(name)) {
        name = shorter;
    }
    name.trim().to_owned()
}

/// `name` without a final `(…)` that holds no `)`, and the spaces before it. One right after a word is the name's own.
fn without_bracket(name: &str) -> Option<&str> {
    let inner = name.strip_suffix(')')?;
    let (before, inside) = inner.rsplit_once('(')?;
    let own = before.ends_with(|c: char| !c.is_whitespace() && c != ')');
    (!own && !inside.contains(')')).then(|| before.trim_end())
}

/// `name` without a final ` - <card code>`: spaces, a dash, spaces, the code.
fn without_code(name: &str) -> Option<&str> {
    let (head, code) = name.rsplit_once(char::is_whitespace)?;
    if !is_card_code(code) {
        return None;
    }
    let before_dash = head.trim_end().strip_suffix('-')?;
    let kept = before_dash.trim_end();
    (kept.len() < before_dash.len()).then_some(kept)
}
