/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 15:07:09.642075
+ Revised: 	2026/12/22 16:56:31.700072
*/

//! The player's TCG+ events: the entered ones and the past ones, paged, each marked when it is already stored. A listing
//! is read one page at a time ([`ListingJob`]), so an import can take its turn between two pages.

use std::collections::BTreeSet;

use timtapper_events::{EventStore, StoreError};
use timtapper_tcg_plus::{EventPage, EventSummary, EventTab, Page, TcgPlus, TcgPlusError};

/// The events asked for per page.
const PAGE: u32 = 50;
/// The most pages read for one tab (5,000 events): a bound, so a list that never ends can't hold the import.
const MAX_PAGES: u32 = 100;

/// One of the player's events, as the list shows it.
pub struct Listing {
    /// TCG+'s id of the event.
    pub id: i64,
    /// The series title, when given.
    pub series_title: Option<String>,
    /// The store or organiser, when given.
    pub organizer: Option<String>,
    /// When it starts, as TCG+ writes it.
    pub start: Option<String>,
    /// Whether it is already stored (an import would refresh it).
    pub imported: bool,
}

/// The TCG+ ids already stored, from one read of the store.
///
/// # Errors
/// [`StoreError`] when the store can't be read.
pub(crate) fn imported_ids(store: &dyn EventStore) -> Result<BTreeSet<i64>, StoreError> {
    Ok(store
        .events()?
        .into_iter()
        .filter_map(|e| e.tcg_plus_event_id)
        .collect())
}

/// The tab read at `index` (the entered ones, then the past ones), or `None` once every tab is read.
fn tab_at(index: usize) -> Option<EventTab> {
    match index {
        0 => Some(EventTab::Entered),
        1 => Some(EventTab::History),
        _ => None,
    }
}

/// The player's events read one page at a time, so an import or a run can take its turn between two pages. A page that
/// fails leaves the job where it was, so the same page is asked again.
#[derive(Default)]
pub struct ListingJob {
    /// The tab being read (an index into [`tab_at`]).
    tab: usize,
    /// The page of that tab.
    page: u32,
    /// The events read so far, in the order TCG+ lists them, each once.
    found: Vec<EventSummary>,
    /// The ids already in `found`.
    seen: BTreeSet<i64>,
}

impl ListingJob {
    /// A job that has read nothing yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Reads the next page; `Ok(true)` when every tab is read. A tab ends at TCG+'s total, a short or empty page, or the
    /// page bound.
    ///
    /// # Errors
    /// Any [`TcgPlusError`] from the page; the job is unchanged then.
    pub async fn step(&mut self, tcg: &TcgPlus) -> Result<bool, TcgPlusError> {
        let Some(tab) = tab_at(self.tab) else {
            return Ok(true);
        };
        let offset = self.page * PAGE;
        let answer: EventPage = tcg.my_events(tab, Page { limit: PAGE, offset }).await?;
        let got = answer.events.len();
        let more = match answer.total {
            Some(total) => offset + PAGE < total,
            None => got == usize::try_from(PAGE).unwrap_or(usize::MAX),
        };
        for summary in answer.events {
            if self.seen.insert(summary.id) {
                self.found.push(summary);
            }
        }
        if got == 0 || !more || self.page + 1 >= MAX_PAGES {
            self.tab += 1;
            self.page = 0;
        } else {
            self.page += 1;
        }
        Ok(tab_at(self.tab).is_none())
    }

    /// The events read, once the job is complete.
    #[must_use]
    pub fn into_events(self) -> Vec<EventSummary> {
        self.found
    }
}

/// The listing, each event marked by whether its id is stored.
#[must_use]
pub(crate) fn listing(events: Vec<EventSummary>, stored: &BTreeSet<i64>) -> Vec<Listing> {
    events
        .into_iter()
        .map(|event| Listing {
            imported: stored.contains(&event.id),
            id: event.id,
            series_title: event.event_series_title,
            organizer: event.organizer_name,
            start: event.start_datetime,
        })
        .collect()
}
