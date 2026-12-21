/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 15:07:09.642075
+ Revised: 	2026/12/21 15:24:53.694016
*/

//! The player's TCG+ events: the entered ones and the past ones, paged, each marked when it is already stored.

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

/// One tab's events, page by page; stops at the last page (by TCG+'s total, or a short or empty page).
async fn tab_events(tcg: &TcgPlus, tab: fn() -> EventTab) -> Result<Vec<EventSummary>, TcgPlusError> {
    let mut all = Vec::new();
    for page in 0..MAX_PAGES {
        let offset = page * PAGE;
        let answer: EventPage = tcg.my_events(tab(), Page { limit: PAGE, offset }).await?;
        let got = answer.events.len();
        let more = match answer.total {
            Some(total) => offset + PAGE < total,
            None => got == usize::try_from(PAGE).unwrap_or(usize::MAX),
        };
        all.extend(answer.events);
        if got == 0 || !more {
            break;
        }
    }
    Ok(all)
}

/// Every event the player entered or has played, once each, in the order TCG+ lists them (entered first, then the past
/// ones, newest first).
///
/// # Errors
/// Any [`TcgPlusError`] from the list's pages.
pub(crate) async fn all_events(tcg: &TcgPlus) -> Result<Vec<EventSummary>, TcgPlusError> {
    let mut found = Vec::new();
    let mut seen = BTreeSet::new();
    let tabs: [fn() -> EventTab; 2] = [|| EventTab::Entered, || EventTab::History];
    for tab in tabs {
        for summary in tab_events(tcg, tab).await? {
            if seen.insert(summary.id) {
                found.push(summary);
            }
        }
    }
    Ok(found)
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
