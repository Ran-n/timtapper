/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 22:31:34.090804
+ Revised: 	2026/12/19 23:22:40.661624
*/

//! The languages and how one is chosen: the one saved in Settings, else the system's, else English.

use crate::locales::{ES, GL};

/// A language the app speaks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Lang {
    /// English, the texts' own wording.
    #[default]
    En,
    /// Spanish.
    Es,
    /// Galician.
    Gl,
}

impl Lang {
    /// Every language, in the order Settings lists them.
    pub const ALL: [Self; 3] = [Self::En, Self::Es, Self::Gl];

    /// The stored code: `"en"`, `"es"` or `"gl"`.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Es => "es",
            Self::Gl => "gl",
        }
    }

    /// The language's name in itself, as Settings shows it.
    #[must_use]
    pub fn native_name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Es => "Español",
            Self::Gl => "Galego",
        }
    }

    /// The language a stored code or a system locale (`"es"`, `"gl-ES"`, `"es_ES.UTF-8"`) names; `None` for any
    /// other.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        let primary = code.split(['-', '_', '.']).next()?.to_ascii_lowercase();
        Self::ALL.into_iter().find(|lang| lang.code() == primary)
    }

    /// `english` in this language; `english` itself when the table has no text for it.
    #[must_use]
    pub fn translate(self, english: &str) -> String {
        let table = match self {
            Self::En => return english.to_owned(),
            Self::Es => ES,
            Self::Gl => GL,
        };
        table
            .binary_search_by(|(key, _)| (*key).cmp(english))
            .map_or_else(|_| english.to_owned(), |i| table[i].1.to_owned())
    }

    /// This language's table: every key with its text; English maps each key to itself.
    #[must_use]
    pub fn table(self) -> Vec<(&'static str, &'static str)> {
        match self {
            Self::En => ES.iter().map(|(key, _)| (*key, *key)).collect(),
            Self::Es => ES.to_vec(),
            Self::Gl => GL.to_vec(),
        }
    }
}

/// The language to speak: the one saved in Settings, else the system's, else English. A saved or system language
/// the app doesn't speak is passed over.
#[must_use]
pub fn pick(saved: Option<&str>, system: Option<&str>) -> Lang {
    saved
        .and_then(Lang::from_code)
        .or_else(|| system.and_then(Lang::from_code))
        .unwrap_or_default()
}

/// `text` with each `{name}` replaced by its value, in one pass: a value is never searched for placeholders, so a
/// value that holds `{name}` stays as it is, and a placeholder no value names stays as it is too.
#[must_use]
pub fn fill(text: &str, values: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open..];
        if let Some((name, value)) = values.iter().find(|(name, _)| is_placeholder(after, name)) {
            out.push_str(value);
            rest = &after[name.len() + 2..];
        } else {
            out.push('{');
            rest = &after[1..];
        }
    }
    out.push_str(rest);
    out
}

/// Whether `text` starts with the placeholder `{name}`.
fn is_placeholder(text: &str, name: &str) -> bool {
    text.strip_prefix('{')
        .and_then(|inner| inner.strip_prefix(name))
        .is_some_and(|inner| inner.starts_with('}'))
}

#[cfg(test)]
mod tests {
    use super::fill;

    #[test]
    fn each_placeholder_is_replaced() {
        assert_eq!(fill("{a} and {b}", &[("a", "1"), ("b", "2")]), "1 and 2");
        assert_eq!(fill("{code!r}", &[("code!r", "'x'")]), "'x'");
    }

    #[test]
    fn a_value_holding_a_placeholder_is_not_filled_again() {
        assert_eq!(fill("{a} {b}", &[("a", "{b}"), ("b", "x")]), "{b} x");
    }

    #[test]
    fn a_placeholder_no_value_names_stays() {
        assert_eq!(fill("{c} {a", &[("a", "1")]), "{c} {a");
        assert_eq!(fill("{{a}}", &[("a", "1")]), "{1}");
    }
}
