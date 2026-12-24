/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 15:07:09.642075
+ Revised: 	2026/12/25 00:04:28.272638
*/

//! The player's TCG+ events: the entered ones and the past ones, paged, each marked when it is already stored. A listing
//! is read one page at a time ([`ListingJob`], or [`read_page`] for one page of one tab), so an import or the kept list
//! can take its turn between two pages.

use std::collections::BTreeSet;

use timtapper_events::{EventStore, StoreError};
use timtapper_tcg_plus::{EventPage, EventSummary, EventTab, Page, TcgPlus, TcgPlusError};

/// The events asked for per page.
pub const PAGE: u32 = 50;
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

/// Where paging of one tab stands: the offset of the next page (the events received so far, whatever the page size
/// asked for), TCG+'s total when it said, the pages read, and the most this paging may read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cursor {
    /// The tab being read.
    pub tab: EventTab,
    /// The offset of the next page.
    pub offset: u32,
    /// TCG+'s total for the tab, once TCG+ has said it.
    pub total: Option<u32>,
    /// The pages read so far for this tab.
    pub pages: u32,
    /// The most pages this paging reads for the tab.
    pub max_pages: u32,
}

impl Cursor {
    /// The start of `tab`, reading at most `max_pages` pages of it.
    #[must_use]
    pub const fn start(tab: EventTab, max_pages: u32) -> Self {
        Self {
            tab,
            offset: 0,
            total: None,
            pages: 0,
            max_pages,
        }
    }
}

/// One page read: its events, TCG+'s total, whether TCG+ has more beyond it, and where the next page starts (none when
/// there is no more or the page bound is reached).
#[derive(Debug)]
pub struct PageRead {
    /// The events in the page, newest first.
    pub events: Vec<EventSummary>,
    /// TCG+'s total for the tab, when it has said.
    pub total: Option<u32>,
    /// Whether TCG+ has events beyond this page.
    pub more: bool,
    /// The cursor of the next page, when one may be read.
    pub next: Option<Cursor>,
}

/// Where the tab goes after a page of `got` events that TCG+ answered with `total`. The next offset is the current one
/// plus the events received, not plus the page size, so a short page can't skip events. Nothing more when the page is
/// empty, the total is reached, or (with no total) the page is short.
fn after(cursor: Cursor, got: u32, total: Option<u32>) -> (bool, Option<Cursor>) {
    let offset = cursor.offset.saturating_add(got);
    let more = got > 0
        && match total {
            Some(total) => offset < total,
            None => got == PAGE,
        };
    let next = (more && cursor.pages + 1 < cursor.max_pages).then_some(Cursor {
        offset,
        total,
        pages: cursor.pages + 1,
        ..cursor
    });
    (more, next)
}

/// Reads the page of `cursor` (one paced call).
///
/// # Errors
/// Any [`TcgPlusError`] from the page.
pub async fn read_page(tcg: &TcgPlus, cursor: Cursor) -> Result<PageRead, TcgPlusError> {
    let answer: EventPage = tcg
        .my_events(
            cursor.tab,
            Page {
                limit: PAGE,
                offset: cursor.offset,
            },
        )
        .await?;
    let got = u32::try_from(answer.events.len()).unwrap_or(u32::MAX);
    let total = answer.total.or(cursor.total);
    let (more, next) = after(cursor, got, total);
    Ok(PageRead {
        events: answer.events,
        total,
        more,
        next,
    })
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
    /// The paging of that tab, once its first page is read.
    cursor: Option<Cursor>,
    /// The pages read so far, over every tab.
    pages_read: u32,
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

    /// Reads the next page; `Ok(true)` when every tab is read. A tab ends at TCG+'s total, a short or empty page with no
    /// total, or the page bound.
    ///
    /// # Errors
    /// Any [`TcgPlusError`] from the page; the job is unchanged then.
    pub async fn step(&mut self, tcg: &TcgPlus) -> Result<bool, TcgPlusError> {
        let Some(tab) = tab_at(self.tab) else {
            return Ok(true);
        };
        let cursor = self.cursor.unwrap_or(Cursor::start(tab, MAX_PAGES));
        let read = read_page(tcg, cursor).await?;
        self.pages_read += 1;
        for summary in read.events {
            if self.seen.insert(summary.event()) {
                self.found.push(summary);
            }
        }
        self.cursor = read.next;
        if self.cursor.is_none() {
            self.tab += 1;
        }
        Ok(tab_at(self.tab).is_none())
    }

    /// The pages read so far, over every tab.
    #[must_use]
    pub fn pages_read(&self) -> u32 {
        self.pages_read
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
            imported: stored.contains(&event.event()),
            id: event.event(),
            series_title: event.event_series_title,
            organizer: event.organizer_name,
            start: event.start_datetime,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{Cursor, EventTab, PAGE, after};

    fn at(offset: u32, total: Option<u32>, pages: u32, max_pages: u32) -> Cursor {
        Cursor {
            tab: EventTab::History,
            offset,
            total,
            pages,
            max_pages,
        }
    }

    #[test]
    fn a_page_smaller_than_asked_continues_at_the_events_received() {
        let (more, next) = after(at(0, Some(355), 0, 100), 20, Some(355));
        assert!(more);
        assert_eq!(next.map(|c| (c.offset, c.pages)), Some((20, 1)));
    }

    #[test]
    fn a_full_page_continues_at_the_page_size() {
        let (_, next) = after(at(50, Some(355), 1, 100), PAGE, Some(355));
        assert_eq!(next.map(|c| c.offset), Some(100));
    }

    #[test]
    fn paging_stops_at_the_total() {
        let (more, next) = after(at(350, Some(355), 7, 100), 5, Some(355));
        assert!(!more);
        assert!(next.is_none());
    }

    #[test]
    fn paging_stops_at_an_empty_page_even_below_the_total() {
        let (more, next) = after(at(40, Some(355), 1, 100), 0, Some(355));
        assert!(!more);
        assert!(next.is_none());
    }

    #[test]
    fn with_no_total_a_full_page_goes_on_and_a_short_one_ends() {
        assert!(after(at(0, None, 0, 100), PAGE, None).1.is_some());
        let (more, next) = after(at(0, None, 0, 100), 3, None);
        assert!(!more);
        assert!(next.is_none());
    }

    #[test]
    fn the_page_bound_ends_paging_while_more_is_known() {
        let (more, next) = after(at(0, Some(355), 0, 1), PAGE, Some(355));
        assert!(more, "TCG+ still has events");
        assert!(next.is_none(), "but this paging reads one page");
    }
}
