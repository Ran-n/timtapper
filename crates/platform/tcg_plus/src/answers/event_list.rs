/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 03:00:00.000000
+ Revised: 	2026/12/24 11:55:33.028096
*/

//! The public event search (`user/event/list`): the events near a point in a date range, read without a sign-in.

use serde::Deserialize;
use serde_json::Value;

use super::fields::{count, or_default, series_or_own, text_or_number};

/// Where the search looks: a point, a date range (`YYYY-MM-DD`, both days included) and a radius in kilometres.
#[derive(Debug, Clone, PartialEq)]
pub struct EventSearch {
    /// The point's latitude.
    pub lat: f64,
    /// The point's longitude.
    pub lng: f64,
    /// The first day to list.
    pub from: String,
    /// The last day to list.
    pub to: String,
    /// The radius in kilometres.
    pub km: u32,
}

/// A place TCG+ gives as `{"x": latitude, "y": longitude}`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    /// The latitude.
    pub lat: f64,
    /// The longitude.
    pub lng: f64,
}

/// An entry fee in minor units (cents) of its currency, an ISO code such as `EUR`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fee {
    /// The amount in hundredths: "6.000" is 600.
    pub minor: i64,
    /// The ISO currency code ("€" is read as `EUR`).
    pub currency: String,
}

/// One event of the search.
#[derive(Debug, Clone, PartialEq)]
pub struct ListedEvent {
    /// TCG+'s event id.
    pub id: i64,
    /// The store or organiser's name (empty when TCG+ gave none).
    pub store: String,
    /// The series title (its name on TCG+), or the event's own title when its series has none.
    pub series_title: Option<String>,
    /// When it starts: TCG+'s wall time in the event's time zone, `YYYY-MM-DDTHH:MM:SS`.
    pub starts: String,
    /// The IANA time zone the start is in.
    pub timezone: String,
    /// When entry opens, as TCG+ writes it (with its UTC offset), when given.
    pub entry_opens: Option<String>,
    /// The place, when TCG+ gives one (`event_place_geo`, or `place_geo` when that is none).
    pub place: Option<Place>,
    /// The entry fee, when TCG+ gives an amount in a currency this app reads.
    pub fee: Option<Fee>,
    /// Whether entry is a lottery (`is_arriving_first` false) rather than first come.
    pub lottery: bool,
    /// How many players may join; `None` when TCG+ hides it or gives none.
    pub capacity: Option<u32>,
    /// Whether TCG+ says the event is full (no place left, not even on the waiting list).
    pub full: bool,
    /// Whether TCG+ says applications are open now (`applicationOpen`).
    pub open: bool,
}

/// One page of the search: TCG+'s total of results (when it says) and the events read from the page. Events that
/// are online, cancelled or unreadable are not in it.
#[derive(Debug, Clone, PartialEq)]
pub struct EventListPage {
    /// How many results the search has in all (`None` when TCG+ doesn't say: paging can't go on then).
    pub total: Option<u32>,
    /// The events of this page, in TCG+'s order.
    pub events: Vec<ListedEvent>,
    /// How many items of the page were unreadable (counted, never named).
    pub unreadable: usize,
    /// How many items TCG+ sent in all, readable or not, online and cancelled ones included: paging advances by this.
    pub received: usize,
}

/// One item of `event_list` as TCG+ writes it; the fields this app reads, each optional unless the event can't be
/// placed in time without it.
#[derive(Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "the answer carries its own flags, each read as TCG+ names it"
)]
struct RawEvent {
    id: i64,
    #[serde(default, deserialize_with = "or_default")]
    organizer_name: String,
    #[serde(default, deserialize_with = "text_or_number")]
    event_series_title: Option<String>,
    #[serde(default, deserialize_with = "text_or_number")]
    title: Option<String>,
    start_datetime: String,
    timezone: String,
    #[serde(default, deserialize_with = "text_or_number")]
    apply_start_datetime: Option<String>,
    #[serde(default, deserialize_with = "place_of")]
    event_place_geo: Option<Place>,
    #[serde(default, deserialize_with = "place_of")]
    place_geo: Option<Place>,
    #[serde(default, deserialize_with = "text_or_number", rename = "entryFee")]
    entry_fee: Option<String>,
    #[serde(default, deserialize_with = "text_or_number")]
    entry_fee_currency_code: Option<String>,
    is_arriving_first: Option<bool>,
    #[serde(default, deserialize_with = "or_default")]
    is_capacity_hidden: bool,
    #[serde(default, deserialize_with = "count")]
    max_join_count: Option<u32>,
    #[serde(default, deserialize_with = "or_default")]
    is_full_without_alternate_winning: bool,
    #[serde(default, deserialize_with = "or_default")]
    is_over_max_join_count: bool,
    #[serde(default, deserialize_with = "or_default")]
    is_canceled: bool,
    #[serde(default, deserialize_with = "text_or_number")]
    online_flag: Option<String>,
    #[serde(default, rename = "applicationOpen", deserialize_with = "text_or_number")]
    application_open: Option<String>,
}

/// What an item of the list is once read: an event listed, or one that is left out (online or cancelled).
enum Read {
    Listed(Box<ListedEvent>),
    Left,
}

/// A `{"x", "y"}` place; anything else reads as no place (a field TCG+ sends oddly is not a reason to refuse the
/// event).
pub(crate) fn place_of<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Option<Place>, D::Error> {
    Ok(Option::<Value>::deserialize(deserializer)?.as_ref().and_then(place))
}

/// The place in a `{"x", "y"}` value: `None` when it isn't one, is off the globe, or is TCG+'s 0, 0 for no place.
fn place(value: &Value) -> Option<Place> {
    let lat = value.get("x")?.as_f64()?;
    let lng = value.get("y")?.as_f64()?;
    let on_globe = (-90.0..=90.0).contains(&lat) && (-180.0..=180.0).contains(&lng);
    (on_globe && !(lat == 0.0 && lng == 0.0)).then_some(Place { lat, lng })
}

/// The fee in minor units (cents) of TCG+'s amount text ("6.000" is 600, "7" is 700); `None` for anything else.
/// Digits past the second decimal are cut: TCG+ writes three decimals with zeros.
fn minor_units(text: &str) -> Option<i64> {
    let text = text.trim();
    let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
    let digits = |part: &str| part.bytes().all(|byte| byte.is_ascii_digit());
    if whole.is_empty() || !digits(whole) || !digits(fraction) {
        return None;
    }
    let cents: i64 = format!("{:0<2}", &fraction[..fraction.len().min(2)]).parse().ok()?;
    whole.parse::<i64>().ok()?.checked_mul(100)?.checked_add(cents)
}

/// The currency code TCG+ writes: a symbol ("€") or a three-letter code in any case; `None` for anything else.
fn currency_code(text: &str) -> Option<String> {
    if text == "€" {
        return Some("EUR".to_owned());
    }
    let letters = text.len() == 3 && text.bytes().all(|byte| byte.is_ascii_alphabetic());
    letters.then(|| text.to_ascii_uppercase())
}

fn fee_of(amount: Option<&str>, currency: Option<&str>) -> Option<Fee> {
    Some(Fee {
        minor: minor_units(amount?)?,
        currency: currency_code(currency?.trim())?,
    })
}

impl RawEvent {
    fn read(self) -> Read {
        if self.online_flag.as_deref() == Some("1") || self.is_canceled {
            return Read::Left;
        }
        let place = self.event_place_geo.or(self.place_geo);
        let fee = fee_of(self.entry_fee.as_deref(), self.entry_fee_currency_code.as_deref());
        Read::Listed(Box::new(ListedEvent {
            id: self.id,
            store: self.organizer_name.trim().to_owned(),
            series_title: series_or_own(self.event_series_title.as_deref(), self.title.as_deref()),
            starts: self.start_datetime,
            timezone: self.timezone,
            entry_opens: self.apply_start_datetime,
            place,
            fee,
            lottery: self.is_arriving_first == Some(false),
            capacity: if self.is_capacity_hidden {
                None
            } else {
                self.max_join_count
            },
            full: self.is_full_without_alternate_winning || self.is_over_max_join_count,
            open: self.application_open.as_deref() == Some("1"),
        }))
    }
}

impl EventListPage {
    /// The page read from TCG+'s `success` part (`event_list` and `total`). An item that doesn't read is counted in
    /// `unreadable` and skipped; the page itself is refused only when it has no `event_list`.
    pub(crate) fn from_answer(value: Value) -> Result<Self, serde_json::Error> {
        #[derive(Deserialize)]
        struct Answer {
            event_list: Vec<Value>,
            #[serde(default, deserialize_with = "count")]
            total: Option<u32>,
        }
        let answer: Answer = serde_json::from_value(value)?;
        let received = answer.event_list.len();
        let mut events = Vec::new();
        let mut unreadable = 0;
        for item in answer.event_list {
            match serde_json::from_value::<RawEvent>(item) {
                Ok(raw) => match raw.read() {
                    Read::Listed(event) => events.push(*event),
                    Read::Left => {}
                },
                Err(_) => unreadable += 1,
            }
        }
        Ok(Self {
            total: answer.total,
            events,
            unreadable,
            received,
        })
    }
}

impl EventSearch {
    /// The search's query for `page`, in the order TCG+'s website sends it.
    pub(crate) fn query(&self, limit: u32, offset: u32) -> Vec<(&'static str, String)> {
        vec![
            ("game_title_id", "4".to_owned()),
            ("current_lat", self.lat.to_string()),
            ("current_lng", self.lng.to_string()),
            ("start_date", self.from.clone()),
            ("end_date", self.to.clone()),
            ("limit", limit.to_string()),
            ("order", "1".to_owned()),
            ("distance", self.km.to_string()),
            ("offset", offset.to_string()),
        ]
    }
}
