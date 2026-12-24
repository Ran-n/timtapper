/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 23:51:13.418055
+ Revised: 	2026/12/25 00:04:26.646187
*/

//! The owner's kept TCG+ list (item 35): shown at once from the store, refreshed behind it (the first page of each tab,
//! merged in), and extended by one older page on request. Sign-out forgets it.

use timtapper_storage::KeptTab;
use timtapper_tcg_importer::{Cursor, ImportError};
use timtapper_tcg_plus::EventTab;
use timtapper_ui_tcg_plus::ListingView;

use super::kept::{self, ENTERED, Extent, PAST};
use super::owner::Owner;
use super::rows;

/// The most pages read of the entered events (5,000 of them): a bound, so a list that never ends can't hold the app.
const ENTERED_PAGES: u32 = 100;

/// The local time to the minute, as the kept tabs record when they were read (`YYYY-MM-DD HH:MM`).
fn read_at() -> String {
    timtapper_clock::now_local_stamp().chars().take(16).collect()
}

impl Owner {
    /// The kept list as it stands (no call): every kept event, marked when stored.
    pub(super) fn kept_view(&self) -> Result<ListingView, ImportError> {
        let entered = self.store.kept_tab(ENTERED).map_err(ImportError::Store)?;
        let past = self.store.kept_tab(PAST).map_err(ImportError::Store)?;
        let stored = rows::stored_ids(&self.store).map_err(ImportError::Store)?;
        Ok(kept::view(
            (&entered.events, entered.refreshed_at.as_deref()),
            (&past.events, past.total, past.refreshed_at.as_deref()),
            &stored,
            self.importer.as_ref().map_or(&[][..], |importer| importer.checking()),
        ))
    }

    /// Reads the entered events and the first page of the past ones, and merges them into the kept list. Each tab is
    /// written only after it is read, so a refused page leaves that tab as it was.
    pub(super) async fn refresh_kept(&mut self) -> Result<ListingView, ImportError> {
        for (tab, number) in [(EventTab::Entered, ENTERED), (EventTab::History, PAST)] {
            self.refresh_tab(tab, number).await?;
        }
        self.entered_stale = false;
        self.keep_store().await?;
        self.kept_view()
    }

    /// Reads `tab` and merges it into its kept list (TCG+'s `number` for the tab): the entered events whole, so one
    /// withdrawn from goes wherever it was, and the first page of the past ones.
    pub(super) async fn refresh_tab(&mut self, tab: EventTab, number: u8) -> Result<(), ImportError> {
        let pages = if number == ENTERED { ENTERED_PAGES } else { 1 };
        let mut read = self.importer()?.page_of(Cursor::start(tab, pages)).await?;
        let mut fresh: Vec<_> = read.events.iter().map(kept::kept_event).collect();
        while let Some(next) = read.next {
            read = self.importer()?.page_of(next).await?;
            fresh = kept::append_page(fresh, read.events.iter().map(kept::kept_event).collect());
        }
        let kept = self.store.kept_tab(number).map_err(ImportError::Store)?;
        let extent = if read.more { Extent::Start } else { Extent::Whole };
        let events = kept::merge_first_page(&kept.events, fresh, extent);
        let total = if read.more { read.total } else { count(&events) };
        let kept = KeptTab {
            events,
            total,
            refreshed_at: Some(read_at()),
        };
        self.store.replace_kept_tab(number, &kept).map_err(ImportError::Store)
    }

    /// Loads the next page of older past events into the kept list.
    pub(super) async fn older_kept(&mut self) -> Result<ListingView, ImportError> {
        let kept = self.store.kept_tab(PAST).map_err(ImportError::Store)?;
        let cursor = Cursor {
            tab: EventTab::History,
            offset: count(&kept.events).unwrap_or(0),
            total: kept.total,
            pages: 0,
            max_pages: 1,
        };
        let read = self.importer()?.page_of(cursor).await?;
        let page = read.events.iter().map(kept::kept_event).collect();
        let events = kept::append_page(kept.events, page);
        let total = if read.more {
            read.total.or(kept.total)
        } else {
            count(&events)
        };
        let kept = KeptTab {
            events,
            total,
            refreshed_at: Some(read_at()),
        };
        self.store.replace_kept_tab(PAST, &kept).map_err(ImportError::Store)?;
        self.keep_store().await?;
        self.kept_view()
    }

    /// Forgets the kept list (sign-out).
    pub(super) async fn forget_kept(&mut self) -> Result<(), ImportError> {
        self.store.clear_kept_list().map_err(ImportError::Store)?;
        self.keep_store().await
    }

    pub(super) async fn keep_store(&self) -> Result<(), ImportError> {
        self.store.keep().await.map_err(ImportError::Store)
    }
}

/// The number of events as TCG+'s total is stored (`None` when it can't be).
fn count(events: &[timtapper_storage::KeptEvent]) -> Option<u32> {
    u32::try_from(events.len()).ok()
}
