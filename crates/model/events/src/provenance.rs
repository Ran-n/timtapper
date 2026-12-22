/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:27:39.811283
+ Revised: 	2026/12/22 17:05:58.865098
*/

//! Where an event or round came from (typed by hand, or gathered from Bandai TCG+), and which of an imported event's
//! or round's fields the person changed by hand after it came in. A refresh from TCG+ never writes a marked field.

/// Where an event or round came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Source {
    /// Typed in by the person: every field is theirs.
    #[default]
    Manual,
    /// Gathered from Bandai TCG+ (its fields are TCG+'s, except the ones marked as the person's).
    TcgPlus,
}

impl Source {
    /// The stored key (`event.source`, `match.source`).
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::Manual => "manual",
            Self::TcgPlus => "tcg_plus",
        }
    }

    /// The source a stored key stands for; `None` for an unknown key.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        match key {
            "manual" => Some(Self::Manual),
            "tcg_plus" => Some(Self::TcgPlus),
            _ => None,
        }
    }
}

/// An event's field the person can change: the marks an imported event keeps (`user_edit`, entity `event`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EventField {
    /// The name.
    Name,
    /// The event type.
    EventType,
    /// The date.
    Date,
    /// Your leader.
    Leader,
    /// The notes.
    Notes,
    /// Where you finished.
    Placement,
    /// How many entered.
    Players,
    /// Whether you left before it ended.
    Dropped,
    /// The set it was played in.
    SetCode,
    /// Finished or reopened by hand.
    Finished,
}

impl EventField {
    /// Every field, in the order of the stored keys.
    pub const ALL: [Self; 10] = [
        Self::Name,
        Self::EventType,
        Self::Date,
        Self::Leader,
        Self::Notes,
        Self::Placement,
        Self::Players,
        Self::Dropped,
        Self::SetCode,
        Self::Finished,
    ];

    /// The stored key (`user_edit.field`).
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::Name => "name",
            Self::EventType => "event_type",
            Self::Date => "date",
            Self::Leader => "leader",
            Self::Notes => "notes",
            Self::Placement => "placement",
            Self::Players => "players",
            Self::Dropped => "dropped",
            Self::SetCode => "set",
            Self::Finished => "finished",
        }
    }

    /// The field a stored key stands for; `None` for an unknown key.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.key() == key)
    }
}

/// A round's field the person can change: the marks on an imported round (`user_edit`, entity `match`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RoundField {
    /// Swiss, top cut or bye.
    Kind,
    /// 1 or 3.
    BestOf,
    /// The opponent's leader.
    Opponent,
    /// The notes.
    Notes,
    /// A game's result or turn order.
    Games,
}

impl RoundField {
    /// Every field, in the order of the stored keys.
    pub const ALL: [Self; 5] = [Self::Kind, Self::BestOf, Self::Opponent, Self::Notes, Self::Games];

    /// The stored key (`user_edit.field`).
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::Kind => "kind",
            Self::BestOf => "best_of",
            Self::Opponent => "opponent",
            Self::Notes => "notes",
            Self::Games => "games",
        }
    }

    /// The field a stored key stands for; `None` for an unknown key.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.key() == key)
    }
}
