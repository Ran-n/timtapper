/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:49:41.370266
+ Revised: 	2026/12/25 00:04:28.371112
*/

//! The event's details (`event/{event}`): what kind of event it is and how it was set up.

use serde::Deserialize;

use super::event_list::{Place, place_of};
use super::fields::{count, or_default, series_or_own, text_or_number};

/// An event's details.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct EventDetail {
    /// The series title (its name on TCG+), or the event's own title when its series has none.
    #[serde(default, deserialize_with = "text_or_number")]
    pub event_series_title: Option<String>,
    /// The series type (TCG+'s number or name for the kind of event).
    #[serde(default, deserialize_with = "text_or_number")]
    pub event_series_type: Option<String>,
    /// The format of the event.
    #[serde(default, deserialize_with = "text_or_number")]
    pub event_format: Option<String>,
    /// The game formats (TCG+'s ids) the event is played in.
    #[serde(default, deserialize_with = "or_default")]
    pub game_format_ids: Vec<i64>,
    /// How players enter (TCG+'s text or number).
    #[serde(default, deserialize_with = "text_or_number")]
    pub entry_type: Option<String>,
    /// The most players who may join.
    #[serde(default, deserialize_with = "count")]
    pub max_join_count: Option<u32>,
    /// The entry fee as TCG+ writes it, in the currency of `entry_fee_currency`: text with decimals ("10.000" for
    /// ten euros, seen live on 2026-12-21), so it is kept as written rather than read as a whole number.
    #[serde(default, deserialize_with = "text_or_number")]
    pub entry_fee: Option<String>,
    /// The currency code of the entry fee.
    #[serde(default, rename = "entry_fee_currency_code")]
    pub entry_fee_currency: Option<String>,
    /// The store or organiser.
    #[serde(default)]
    pub organizer_name: Option<String>,
    /// The store's place (`event_place_geo`, or `place_geo` when that is none), when TCG+ gives one.
    #[serde(default, deserialize_with = "place_of")]
    pub event_place_geo: Option<Place>,
    /// When it starts, as TCG+ writes it.
    #[serde(default, deserialize_with = "text_or_number")]
    pub start_datetime: Option<String>,
    /// The time zone the start is in.
    #[serde(default, deserialize_with = "text_or_number")]
    pub timezone: Option<String>,
    /// How many players applied (sent beside the event, so filled in after reading it).
    #[serde(skip)]
    pub count_applicants: Option<u32>,
    /// Whether the event isn't run on TCG+ (its results are not there to read).
    #[serde(default, deserialize_with = "or_default")]
    pub no_use_tcg_plus: bool,
}

#[derive(Deserialize)]
struct TitledDetail {
    #[serde(flatten)]
    detail: EventDetail,
    /// The event's own title, beside its series'.
    #[serde(default, deserialize_with = "text_or_number")]
    event_title: Option<String>,
}

#[derive(Deserialize)]
struct DetailAnswer {
    event: TitledDetail,
    #[serde(default, deserialize_with = "count")]
    count_applicants: Option<u32>,
}

impl EventDetail {
    /// The details read from TCG+'s `success` part; `event` is required, there is nothing else to read without it.
    pub(crate) fn from_answer(value: serde_json::Value) -> Result<Self, serde_json::Error> {
        let answer: DetailAnswer = serde_json::from_value(value)?;
        let TitledDetail { detail, event_title } = answer.event;
        Ok(Self {
            event_series_title: series_or_own(detail.event_series_title.as_deref(), event_title.as_deref()),
            count_applicants: answer.count_applicants,
            ..detail
        })
    }
}
