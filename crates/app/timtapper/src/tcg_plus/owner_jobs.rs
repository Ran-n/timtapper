/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 16:42:25.830395
+ Revised: 	2026/12/23 02:35:08.146991
*/

//! The owner's background jobs: the player's listing read one page at a time (its screens wait for the answer, and an
//! "Import all" queues from it), and the import-all run's steps. Each unit of work here is one paced call or less, so
//! the owner takes the commands waiting between them.

use timtapper_tcg_importer::{ImportError, Listing, ListingJob, finish_listing, possible_twins};
use timtapper_tcg_plus::EventSummary;
use timtapper_ui_tcg_plus::TcgRow;

use super::owner::{Owner, Reply, answer};
use super::rows;

/// What a listing is read for: the screens that asked (and wait for its rows), or the queue of an "Import all".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    /// The rows, for the screens.
    Show,
    /// The unimported events, queued for a run when the listing is complete.
    Queue,
}

/// The listing being read: its job, the screens waiting for its answer, and what it is read for.
pub struct Listed {
    /// The pages read so far.
    pub(super) job: ListingJob,
    /// The screens waiting for the rows; all get the same answer.
    pub(super) waiters: Vec<Reply<Vec<TcgRow>>>,
    /// What the listing is read for: the screens, or the queue of an "Import all" asked while it was read.
    pub(super) purpose: Purpose,
}

impl Listed {
    /// A listing that has read nothing and has no one waiting yet.
    pub(super) fn new() -> Self {
        Self {
            job: ListingJob::new(),
            waiters: Vec::new(),
            purpose: Purpose::Show,
        }
    }
}

impl Owner {
    /// The listing in progress, started when none is.
    pub(super) fn listing_or_new(&mut self) -> &mut Listed {
        self.listing.get_or_insert_with(Listed::new)
    }

    /// One unit of background work: a listing page or a run step. They take turns when both are waiting.
    pub(super) async fn work(&mut self) {
        let listing_turn = self.listing_turn;
        self.listing_turn = !listing_turn;
        if self.listing.is_some() && (listing_turn || !self.running) {
            self.list_page().await;
        } else {
            self.run_step().await;
        }
    }

    /// Reads the next page of the listing, or completes it.
    async fn list_page(&mut self) {
        let Some(mut listed) = self.listing.take() else {
            return;
        };
        let step = match self.importer() {
            Ok(importer) => importer.list_page(&mut listed.job).await,
            Err(error) => Err(error),
        };
        match step {
            Ok(false) => self.listing = Some(listed),
            Ok(true) => self.complete_listing(listed),
            Err(error) => self.fail_listing(listed.waiters, listed.purpose, &error),
        }
    }

    /// The listing is complete: its rows answer every waiter, its titles are kept for the run's progress line, and an
    /// "Import all" asked meanwhile queues the unimported events.
    fn complete_listing(&mut self, listed: Listed) {
        let Listed { job, waiters, purpose } = listed;
        match self.read_rows(job.into_events()) {
            Ok((listing, rows)) => {
                self.remember_titles(&listing);
                self.answer_all(waiters, Ok(rows));
                if purpose == Purpose::Queue {
                    self.queue_listing(&listing);
                }
            }
            Err(error) => self.fail_listing(waiters, purpose, &error),
        }
    }

    /// The listing as the screens show it, read against the store at the end of the pages.
    fn read_rows(&self, events: Vec<EventSummary>) -> Result<(Vec<Listing>, Vec<TcgRow>), ImportError> {
        let listing = finish_listing(&self.store, events)?;
        let stored = rows::stored_ids(&self.store).map_err(ImportError::Store)?;
        let checking = self.importer.as_ref().map_or(&[][..], |importer| importer.checking());
        let rows = rows::rows(&listing, &stored, checking);
        Ok((listing, rows))
    }

    fn remember_titles(&self, listing: &[Listing]) {
        let mut titles = self.link.titles.borrow_mut();
        titles.clear();
        for event in listing {
            titles.insert(event.id, rows::title_of(event));
        }
    }

    /// Answers every waiter with the same rows (or the same refusal).
    fn answer_all(&self, waiters: Vec<Reply<Vec<TcgRow>>>, result: Result<Vec<TcgRow>, ImportError>) {
        let settled = self.settle(result);
        for waiter in waiters {
            answer(waiter, settled.clone());
        }
    }

    /// Queues the unimported events of a complete listing, and starts the run when none is going on.
    fn queue_listing(&mut self, listing: &[Listing]) {
        let store = self.store.clone();
        let queued = self.importer().and_then(|importer| {
            let twins = possible_twins(&store, listing)?;
            importer.queue_listed(listing, &twins)
        });
        match queued {
            Ok(_) => {
                if !self.running {
                    self.start_run();
                }
            }
            Err(error) => self.fail_run(&error),
        }
    }

    /// A listing that couldn't be read: its waiters are told why, and an "Import all" that waited for it stops.
    fn fail_listing(&mut self, waiters: Vec<Reply<Vec<TcgRow>>>, purpose: Purpose, error: &ImportError) {
        let reason = self.reason_of(error);
        for waiter in waiters {
            answer(waiter, Err(reason));
        }
        if purpose == Purpose::Queue {
            self.show_stop(reason);
        }
    }

    /// One step of the import-all run: the next queued event, or the end of the run.
    async fn run_step(&mut self) {
        let store = self.store.clone();
        let Some(importer) = self.importer.as_mut() else {
            tracing::error!("the TCG+ run has no importer: it stops");
            self.running = false;
            return;
        };
        if importer.run_step(&store).await.is_some() {
            self.running = false;
        }
    }
}
