/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 16:42:26.800266
+ Revised: 	2026/12/23 00:09:29.747367
*/

//! The importer's listing: the player's events read through a [`ListingJob`] (one page at a time, so an import can run
//! between pages), and the import queue filled from a listing.

use timtapper_tcg_plus::{EventSummary, TcgPlusError};

use crate::{
    LOG,
    error::ImportError,
    importer::Importer,
    list::{Cursor, Listing, ListingJob, PageRead, imported_ids, listing, read_page},
    queue::Queue,
    shared::Shared,
    token::TokenVault,
};

/// The listing as the screens show it: each event marked when it is stored, read now (after its pages).
///
/// # Errors
/// [`ImportError::Store`] when the store can't be read.
pub fn finish_listing<S: Shared>(store: &S, events: Vec<EventSummary>) -> Result<Vec<Listing>, ImportError> {
    let stored = store.with(|s| imported_ids(s))?;
    Ok(listing(events, &stored))
}

impl<V: TokenVault, Q: Queue> Importer<V, Q> {
    /// The player's TCG+ events, each marked when it is already stored, read page by page to the end.
    ///
    /// # Errors
    /// [`ImportError`] when TCG+ refuses a page or the store can't be read.
    pub async fn listing<S: Shared>(&mut self, store: &S) -> Result<Vec<Listing>, ImportError> {
        let mut job = ListingJob::new();
        while !self.list_page(&mut job).await? {}
        finish_listing(store, job.into_events())
    }

    /// Reads the next page of a listing; `Ok(true)` when the list is complete. A sign-in TCG+ says has expired is
    /// renewed once, and the same page is asked again.
    ///
    /// # Errors
    /// [`ImportError`] when the page is refused (the job stays where it was).
    pub async fn list_page(&mut self, job: &mut ListingJob) -> Result<bool, ImportError> {
        match job.step(&self.tcg).await {
            Err(TcgPlusError::SignedOut) => {
                self.renew().await?;
                job.step(&self.tcg).await.map_err(ImportError::from)
            }
            other => other.map_err(ImportError::from),
        }
    }

    /// Reads one page at `cursor` (the kept list's refresh and its older pages). A sign-in TCG+ says has expired is
    /// renewed once, and the page is asked again.
    ///
    /// # Errors
    /// [`ImportError`] when the page is refused.
    pub async fn page_of(&mut self, cursor: Cursor) -> Result<PageRead, ImportError> {
        match read_page(&self.tcg, cursor).await {
            Err(TcgPlusError::SignedOut) => {
                self.renew().await?;
                read_page(&self.tcg, cursor).await.map_err(ImportError::from)
            }
            other => other.map_err(ImportError::from),
        }
    }

    /// Queues every TCG+ event not yet stored (behind what is queued already) and keeps the queue. Returns how many were
    /// queued.
    ///
    /// # Errors
    /// [`ImportError`] as for [`Importer::listing`], or [`ImportError::Keep`] when the queue can't be saved.
    pub async fn queue_unimported<S: Shared>(&mut self, store: &S) -> Result<usize, ImportError> {
        let listed = self.listing(store).await?;
        self.queue_listed(&listed)
    }

    /// Queues the listed events not yet stored, behind the queue, and keeps it. When the queue was empty, the batch's
    /// counts start again. Returns how many were queued.
    ///
    /// # Errors
    /// [`ImportError::Keep`] when the queue can't be saved.
    pub fn queue_listed(&mut self, listed: &[Listing]) -> Result<usize, ImportError> {
        let fresh: Vec<i64> = listed
            .iter()
            .filter(|event| !event.imported && !self.ids.contains(&event.id))
            .map(|event| event.id)
            .collect();
        if self.ids.is_empty() {
            self.progress.done = 0;
            self.progress.skipped = 0;
        }
        self.ids.extend(&fresh);
        self.keep_queue()?;
        self.recount();
        self.notify();
        tracing::info!(target: LOG, queued = fresh.len(), listed = listed.len(), "TCG+ events queued");
        Ok(fresh.len())
    }
}
