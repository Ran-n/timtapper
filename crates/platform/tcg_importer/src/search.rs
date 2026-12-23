/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 04:30:00.000000
+ Revised: 	2026/12/23 04:30:00.000000
*/

//! The Upcoming tab's search (item 55): TCG+'s public event search, read page by page through the client's pacer. It
//! needs no sign-in. Paging advances by the items each page held (online and cancelled ones included), so a short page
//! can't skip events; it stops at the reported total, at an empty page, when TCG+ gives no total, or at the page cap.

use timtapper_tcg_plus::{EventSearch, ListedEvent, Page};

use crate::{LOG, error::ImportError, importer::Importer, queue::Queue, token::TokenVault};

/// How many events one page asks for (TCG+'s own page size).
const PAGE: u32 = 50;

/// The most pages one search reads: a bound on the calls a single open makes.
const MAX_PAGES: u32 = 10;

/// What a search found: the readable events in TCG+'s order, how many items were unreadable, and how many pages it
/// read.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Found {
    /// The readable events of every page read.
    pub events: Vec<ListedEvent>,
    /// The items that didn't read (counted, never named).
    pub unreadable: usize,
    /// How many pages were read.
    pub pages: u32,
}

/// Whether paging goes on after a page: the page held items, the total (when TCG+ gives one) isn't reached, and the
/// cap isn't.
fn more(received: usize, offset: u32, total: Option<u32>, pages: u32) -> bool {
    received > 0 && pages < MAX_PAGES && total.is_some_and(|total| offset < total)
}

impl<V: TokenVault, Q: Queue> Importer<V, Q> {
    /// Reads every page of `search`, from the first (TCG+'s total says where the search ends).
    ///
    /// # Errors
    /// [`ImportError`] when a page is refused; the events read so far are dropped with it, so the caller keeps what it
    /// had.
    pub async fn search_events(&mut self, search: &EventSearch) -> Result<Found, ImportError> {
        let mut found = Found {
            events: Vec::new(),
            unreadable: 0,
            pages: 0,
        };
        let mut offset = 0;
        loop {
            let page = self
                .tcg
                .search_events(search, Page { limit: PAGE, offset })
                .await
                .map_err(ImportError::from)?;
            found.pages += 1;
            found.unreadable += page.unreadable;
            found.events.extend(page.events);
            offset += u32::try_from(page.received).unwrap_or(PAGE);
            if !more(page.received, offset, page.total, found.pages) {
                break;
            }
        }
        if found.unreadable > 0 {
            tracing::warn!(target: LOG, unreadable = found.unreadable, "upcoming items left out: unreadable");
        }
        tracing::info!(target: LOG, events = found.events.len(), pages = found.pages, "upcoming events read");
        Ok(found)
    }
}

#[cfg(test)]
mod tests {
    use super::more;

    #[test]
    fn paging_stops_at_the_total_an_empty_page_or_the_cap() {
        assert!(more(50, 50, Some(120), 1));
        assert!(!more(20, 120, Some(120), 3), "the total is reached");
        assert!(!more(0, 50, Some(120), 2), "an empty page ends it");
        assert!(!more(50, 50, None, 1), "no total, no paging");
        assert!(!more(50, 500, Some(900), 10), "the page cap ends it");
    }
}
