/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/25 16:33:11.673748
+ Revised: 	2026/12/25 17:59:59.052892
*/

//! How a list of records (the matchups, the opponents) is searched, narrowed and ordered.

use std::cmp::{Ordering, Reverse};

use timtapper_events::{Record, fold};

use crate::matchups::by_rate;

/// What a list puts first.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Order {
    /// The most matches.
    #[default]
    MostPlayed,
    /// The highest win rate.
    BestRate,
    /// The lowest win rate.
    WorstRate,
    /// The newest match.
    Recent,
}

impl Order {
    /// Every order, as the lists offer them.
    pub const ALL: [Self; 4] = [Self::MostPlayed, Self::BestRate, Self::WorstRate, Self::Recent];

    /// The key it is remembered under.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::MostPlayed => "most",
            Self::BestRate => "best",
            Self::WorstRate => "worst",
            Self::Recent => "recent",
        }
    }

    /// The order `key` names; `None` for any other text.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|order| order.key() == key)
    }
}

/// How a list is searched, narrowed and ordered.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Listing {
    /// Text in the name, trimmed, whatever its case or accents.
    pub query: String,
    /// The fewest matches a row needs; 0 keeps every row.
    pub at_least: usize,
    /// What comes first.
    pub order: Order,
}

impl Listing {
    /// Whether it can leave rows out.
    #[must_use]
    pub fn narrows(&self) -> bool {
        self.at_least > 0 || !self.query.trim().is_empty()
    }
}

/// What a row is searched and ordered by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListKey {
    /// The text a search looks in.
    pub text: String,
    /// The matches.
    pub record: Record,
    /// The day of the newest match, `YYYY-MM-DD`; empty when the list doesn't know it.
    pub last_played: String,
}

/// The rows `listing` keeps, in its order. Rows it can't tell apart stay as they came, and equal win rates put the one
/// with more matches first, whichever end is asked for: it says more.
#[must_use]
pub fn arranged<T>(rows: Vec<T>, listing: &Listing, key_of: impl Fn(&T) -> ListKey) -> Vec<T> {
    let query = fold(listing.query.trim());
    let mut kept: Vec<(ListKey, T)> = rows
        .into_iter()
        .map(|row| (key_of(&row), row))
        .filter(|(key, _)| key.record.games() >= listing.at_least && fold(&key.text).contains(&query))
        .collect();
    kept.sort_by(|(a, _), (b, _)| compare(a, b, listing.order));
    kept.into_iter().map(|(_, row)| row).collect()
}

fn compare(a: &ListKey, b: &ListKey, order: Order) -> Ordering {
    let more_played = Reverse(a.record.games()).cmp(&Reverse(b.record.games()));
    match order {
        Order::MostPlayed => more_played,
        Order::BestRate => by_rate(b.record, a.record).then(more_played),
        Order::WorstRate => by_rate(a.record, b.record).then(more_played),
        Order::Recent => b.last_played.cmp(&a.last_played),
    }
}
