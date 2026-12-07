/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:06.365209
+ Revised: 	2026/12/05 21:44:35.019246
*/

//! A leader as the app shows it, and searching and filtering the catalogue (`catalog/repository.py`'s `search` and
//! `filter_leaders`).

/// The names players call these leaders: the full ones crowd a round row.
const SHORT_NAMES: [(&str, &str); 2] = [
    ("Donquixote Doflamingo", "Doflamingo"),
    ("Eustass\"Captain\"Kid", "Kid"),
];

/// A leader card in the catalogue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Leader {
    /// The database id.
    pub id: i64,
    /// The card code, e.g. `"OP01-001"`.
    pub code: String,
    /// The character's name.
    pub name: String,
    /// The set it was printed in; `None` for a placeholder added for an unknown code.
    pub set_code: Option<String>,
    /// Its card colours, in the card's order (`"Red"`, `"Green"`…).
    pub colors: Vec<String>,
}

impl Leader {
    /// `"Name · CODE"`, for pickers.
    #[must_use]
    pub fn label(&self) -> String {
        format!("{} · {}", self.name, self.code)
    }

    /// What players call the leader, for tight rows; the full name everywhere there's room.
    #[must_use]
    pub fn short_name(&self) -> &str {
        SHORT_NAMES
            .iter()
            .find(|(full, _)| *full == self.name)
            .map_or(&self.name, |(_, short)| short)
    }

    fn haystack(&self) -> String {
        format!("{} {} {}", self.name, self.code, self.colors.join(" ")).to_lowercase()
    }
}

/// The leaders matching every word of `query` in their name, code or colours, ignoring case; all of them for a
/// blank query.
#[must_use]
pub fn search<'a>(leaders: &'a [Leader], query: &str) -> Vec<&'a Leader> {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    leaders
        .iter()
        .filter(|leader| {
            let hay = leader.haystack();
            words.iter().all(|w| hay.contains(w.as_str()))
        })
        .collect()
}

/// What a leader list is narrowed to: a search text, colours every leader must have (each one narrows), a set.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LeaderFilter {
    /// Words to [`search`] for.
    pub query: String,
    /// Colours a leader must all have.
    pub colors: Vec<String>,
    /// The set a leader must come from; `None` or empty for any.
    pub set_code: Option<String>,
}

/// [`search`], then keep the leaders having every colour of `filter` and, when given, its set.
#[must_use]
pub fn filter_leaders<'a>(leaders: &'a [Leader], filter: &LeaderFilter) -> Vec<&'a Leader> {
    let set = filter.set_code.as_deref().filter(|s| !s.is_empty());
    search(leaders, &filter.query)
        .into_iter()
        .filter(|leader| filter.colors.iter().all(|c| leader.colors.contains(c)))
        .filter(|leader| set.is_none_or(|s| leader.set_code.as_deref() == Some(s)))
        .collect()
}
