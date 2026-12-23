/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 04:50:00.000000
+ Revised: 	2026/12/23 04:50:00.000000
*/

//! What the Upcoming tab shows (item 55): the view the app builds from TCG+'s public search and the stores the person
//! has played at. Plain data, so the screen never reads the store or TCG+ itself.

/// The radius choices the tab offers, in kilometres.
pub const RADII: [u32; 4] = [5, 10, 25, 50];

/// A store the person has played at, to centre the search on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Centre {
    /// The store's name, as the import stores it.
    pub store: String,
    /// How many of the person's events were held there.
    pub played: u32,
}

/// An entry fee: an amount in minor units (hundredths) of its ISO currency.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Price {
    /// The amount in hundredths.
    pub minor: i64,
    /// The ISO currency code, `EUR` for "€".
    pub currency: String,
}

/// The state of an event's entry, as the chip shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpcomingState {
    /// The person is in it already (their entered list).
    Entered,
    /// No place left.
    Full,
    /// Entry is a lottery.
    Lottery,
    /// Entry is open now (first come).
    Open,
    /// Entry opens at this time (TCG+'s text, with its offset).
    Opens(String),
}

/// One event of the search, as a row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpcomingRow {
    /// TCG+'s event id.
    pub tcg_id: i64,
    /// The short name shown on the row.
    pub title: String,
    /// The store or organiser's name.
    pub store: String,
    /// The start, as TCG+ writes it (wall time in the event's zone).
    pub starts: String,
    /// The entry fee, when TCG+ gives one this app reads.
    pub price: Option<Price>,
    /// How many players may join; `None` when TCG+ hides it.
    pub capacity: Option<u32>,
    /// Whether entry is a lottery.
    pub lottery: bool,
    /// The entry's state.
    pub state: UpcomingState,
}

/// The whole tab: the stores to choose from, the one searched, the radius, the window and the events soonest first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UpcomingView {
    /// The stores the person has played at, most played first (empty when there are none).
    pub centres: Vec<Centre>,
    /// The store searched around, when there is one.
    pub chosen: Option<String>,
    /// The radius in kilometres.
    pub km: u32,
    /// The events found, soonest first.
    pub rows: Vec<UpcomingRow>,
    /// The first day searched (`YYYY-MM-DD`, today).
    pub from: String,
    /// The last day searched (`YYYY-MM-DD`).
    pub to: String,
}
