/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:49:41.471726
+ Revised: 	2026/12/25 00:04:28.405999
*/

//! The player's events (`my/event`): the tabs, the paging, and each event's summary.

use serde::Deserialize;

use super::fields::{count, int, or_default, series_or_own, text_or_number};

/// The list TCG+'s site shows for the player's events.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventTab {
    /// Entered and coming (tab 1).
    Entered,
    /// Lottery results, Japan only (tab 2).
    Lottery,
    /// Past events (tab 3); needs `past_event_display_flg=1`, or every tab answers a total of 0.
    History,
}

impl EventTab {
    /// The tab's number in TCG+'s `selected_tab`.
    #[must_use]
    pub const fn number(self) -> u8 {
        match self {
            Self::Entered => 1,
            Self::Lottery => 2,
            Self::History => 3,
        }
    }

    /// Whether the list needs `past_event_display_flg=1` to show anything.
    #[must_use]
    pub const fn needs_past_flag(self) -> bool {
        matches!(self, Self::History)
    }
}

/// A page of the list: how many to ask for and where it starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Page {
    /// The most events in the page.
    pub limit: u32,
    /// How many events come before it.
    pub offset: u32,
}

/// One page of the player's events.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventPage {
    /// How many events the tab holds in all (`None` when TCG+ doesn't say: paging can't go on then).
    pub total: Option<u32>,
    /// The events in this page, newest first.
    pub events: Vec<EventSummary>,
}

/// One of the player's events (an entry in `my/event`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct EventSummary {
    /// TCG+'s id of this row: the event's, or an entry's own when `event_id` says which event it is for. Every other
    /// call takes [`EventSummary::event`].
    pub id: i64,
    /// When it starts, as TCG+ writes it.
    #[serde(default, deserialize_with = "text_or_number")]
    pub start_datetime: Option<String>,
    /// The time zone the start is in.
    #[serde(default, deserialize_with = "text_or_number")]
    pub timezone: Option<String>,
    /// The event's series title (its name on TCG+'s list, such as "Regionals"), or its own when its series has none.
    #[serde(default, deserialize_with = "text_or_number")]
    pub event_series_title: Option<String>,
    /// The store or organiser.
    #[serde(default)]
    pub organizer_name: Option<String>,
    /// How many teams were in it (a team event; `None` for a single-player one).
    #[serde(default, deserialize_with = "count")]
    pub team_count: Option<u32>,
    /// The player's status in the team (TCG+'s number).
    #[serde(default, deserialize_with = "int")]
    pub team_status_id: Option<i64>,
    /// The event this entry is for, when the entry has its own `id` (a withdrawal tells the two apart).
    #[serde(default, deserialize_with = "int")]
    pub event_id: Option<i64>,
}

impl EventSummary {
    /// The event this row is for, the id every other call takes: its `event_id` when it has one, else its own `id`.
    #[must_use]
    pub fn event(&self) -> i64 {
        self.event_id.filter(|id| *id != 0).unwrap_or(self.id)
    }
}

#[derive(Deserialize)]
struct TitledSummary {
    #[serde(flatten)]
    summary: EventSummary,
    /// The event's own title, beside its series'.
    #[serde(default, deserialize_with = "text_or_number")]
    title: Option<String>,
}

impl TitledSummary {
    fn named(self) -> EventSummary {
        EventSummary {
            event_series_title: series_or_own(self.summary.event_series_title.as_deref(), self.title.as_deref()),
            ..self.summary
        }
    }
}

#[derive(Deserialize)]
struct PageAnswer {
    #[serde(default, deserialize_with = "or_default")]
    events: Vec<TitledSummary>,
    #[serde(default, deserialize_with = "count")]
    total: Option<u32>,
}

impl EventPage {
    /// The page read from TCG+'s `success` part.
    pub(crate) fn from_answer(value: serde_json::Value) -> Result<Self, serde_json::Error> {
        let answer: PageAnswer = serde_json::from_value(value)?;
        Ok(Self {
            total: answer.total,
            events: answer.events.into_iter().map(TitledSummary::named).collect(),
        })
    }
}
