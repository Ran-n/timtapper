/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:27:39.811283
+ Revised: 	2026/12/23 00:59:21.200920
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
    /// Where it was held, typed by hand.
    Store,
}

impl EventField {
    /// Every field, in the order of the stored keys.
    pub const ALL: [Self; 11] = [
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
        Self::Store,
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
            Self::Store => "store",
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
    /// The opponent's name: the person typed or changed it, so a refresh from TCG+ leaves it alone.
    OpponentName,
    /// The notes.
    Notes,
    /// Game `n`'s result (`results:n`): the person changed it, so a refresh leaves that game's result alone.
    Results(u8),
    /// Game `n`'s turn order and die roll (`turn_order:n`): the person entered them, so a refresh leaves them alone.
    TurnOrder(u8),
}

/// The games a round can hold: the best of 3 is the most.
const GAMES: [u8; 3] = [1, 2, 3];

impl RoundField {
    /// Every field, in the order of the stored keys: the round's own fields, then each game's result and turn order.
    pub const ALL: [Self; 11] = [
        Self::Kind,
        Self::BestOf,
        Self::Opponent,
        Self::OpponentName,
        Self::Notes,
        Self::Results(1),
        Self::Results(2),
        Self::Results(3),
        Self::TurnOrder(1),
        Self::TurnOrder(2),
        Self::TurnOrder(3),
    ];

    /// The stored key (`user_edit.field`).
    #[must_use]
    pub fn key(self) -> String {
        match self {
            Self::Kind => "kind".into(),
            Self::BestOf => "best_of".into(),
            Self::Opponent => "opponent".into(),
            Self::OpponentName => "opponent_name".into(),
            Self::Notes => "notes".into(),
            Self::Results(game_no) => format!("results:{game_no}"),
            Self::TurnOrder(game_no) => format!("turn_order:{game_no}"),
        }
    }

    /// The field a stored key stands for; `None` for an unknown key.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        match key {
            "kind" => Some(Self::Kind),
            "best_of" => Some(Self::BestOf),
            "opponent" => Some(Self::Opponent),
            "opponent_name" => Some(Self::OpponentName),
            "notes" => Some(Self::Notes),
            _ => {
                let (name, game) = key.split_once(':')?;
                let game_no = GAMES.into_iter().find(|n| n.to_string() == game)?;
                match name {
                    "results" => Some(Self::Results(game_no)),
                    "turn_order" => Some(Self::TurnOrder(game_no)),
                    _ => None,
                }
            }
        }
    }
}
