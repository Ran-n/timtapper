/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 16:42:26.800266
+ Revised: 	2026/12/23 03:06:42.793480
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

    /// Queues every TCG+ event not yet stored (behind what is queued already) and keeps the queue. An event that may
    /// already be stored by hand (see [`possible_twins`]) is set aside in the check list instead. Returns how many were
    /// queued.
    ///
    /// # Errors
    /// [`ImportError`] as for [`Importer::listing`], or [`ImportError::Keep`] when the queue can't be saved.
    pub async fn queue_unimported<S: Shared>(&mut self, store: &S) -> Result<usize, ImportError> {
        let listed = self.listing(store).await?;
        let twins = possible_twins(store, &listed)?;
        self.queue_listed(&listed, &twins)
    }

    /// Queues the listed events not yet stored, behind the queue, and keeps it; the ones in `twins` are set aside to be
    /// checked instead. When the queue was empty, the batch's counts start again. Returns how many were queued.
    ///
    /// # Errors
    /// [`ImportError::Keep`] when the queue or the check list can't be saved.
    pub fn queue_listed(&mut self, listed: &[Listing], twins: &[i64]) -> Result<usize, ImportError> {
        let fresh: Vec<i64> = listed
            .iter()
            .filter(|event| !event.imported && !self.ids.contains(&event.id) && !self.check.contains(&event.id))
            .map(|event| event.id)
            .collect();
        let (set_aside, queued): (Vec<i64>, Vec<i64>) = fresh.into_iter().partition(|id| twins.contains(id));
        if self.ids.is_empty() {
            self.progress.done = 0;
            self.progress.skipped = 0;
        }
        self.ids.extend(&queued);
        self.check.extend(&set_aside);
        self.keep_queue()?;
        self.keep_check()?;
        self.recount();
        self.notify();
        tracing::info!(target: LOG, queued = queued.len(), set_aside = set_aside.len(), listed = listed.len(), "TCG+ events queued");
        Ok(queued.len())
    }
}

/// The listed events that may already be stored by hand: an event of their day the person added by hand. They are set
/// aside to be checked (item 49), not imported, so Import all can't make a second copy of them.
///
/// # Errors
/// [`ImportError::Store`] when the store can't be read.
pub fn possible_twins<S: Shared>(store: &S, listed: &[Listing]) -> Result<Vec<i64>, ImportError> {
    let mut twins = Vec::new();
    for event in listed.iter().filter(|event| !event.imported) {
        let Some(day) = event
            .start
            .as_deref()
            .map(|start| start.chars().take(10).collect::<String>())
        else {
            continue;
        };
        if !store.with(|s| s.candidates_for(&day))?.is_empty() {
            twins.push(event.id);
        }
    }
    Ok(twins)
}
