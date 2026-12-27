/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 16:42:25.830395
+ Revised: 	2026/12/27 06:08:09.266588
*/

//! The owner's background jobs: the listing an "Import all" reads one page at a time (then queues the unimported
//! events from it), and the import-all run's steps. Each unit of work here is one paced call or less, so the owner
//! takes the commands waiting between them.

use timtapper_tcg_import::ImportReason;
use timtapper_tcg_importer::{ImportError, Listing, ListingJob, RunState, finish_listing, possible_twins};
use timtapper_ui_tcg_plus::{RunPhase, RunView};

use super::owner::Owner;

/// The listing an "Import all" is reading: its job, which queues the unimported events when complete.
pub struct Listed {
    /// The pages read so far.
    pub(super) job: ListingJob,
}

impl Listed {
    /// A listing that has read nothing yet.
    pub(super) fn new() -> Self {
        Self { job: ListingJob::new() }
    }
}

/// Whether an Import all is still to be finished, as kept for the next start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum RunGoing {
    /// It is under way, or lost the connection: the next start carries on.
    Yes,
    /// It ended, the person cancelled it, or its stop needs the person.
    No,
}

impl RunGoing {
    /// After a stop: only a lost connection mends by itself (a block, say, waits for the person's Resume).
    pub(super) fn after(reason: ImportReason) -> Self {
        if reason == ImportReason::Network {
            Self::Yes
        } else {
            Self::No
        }
    }
}

impl Owner {
    /// The person asked for every event: the list is read, then what isn't stored is imported.
    pub(super) fn run_all(&mut self) {
        self.note_going(RunGoing::Yes);
        self.listing_or_new();
    }

    /// At the start: an Import all the app was closed in the middle of goes on, from a fresh list (its titles and the
    /// events since); what was imported is not imported again.
    pub(super) fn carry_on(&mut self) {
        let going = self.settings.get(timtapper_prefs::TCG_PLUS_RUN_GOING);
        if going.as_deref() == Some("true") && self.signed_in() {
            tracing::info!(target: "timtapper::tcg_import", "an unfinished TCG+ import carries on");
            self.listing_or_new();
        }
    }

    /// Keeps whether the next start carries the run on.
    pub(super) fn note_going(&self, going: RunGoing) {
        let value = if going == RunGoing::Yes { "true" } else { "" };
        if let Err(why) = self.settings.set(timtapper_prefs::TCG_PLUS_RUN_GOING, value) {
            tracing::error!(%why, "whether the TCG+ import goes on was not kept");
        }
    }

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

    /// Reads the next page of the listing, or completes it. The run's bar shows which page is being read.
    async fn list_page(&mut self) {
        let Some(mut listed) = self.listing.take() else {
            return;
        };
        let page = listed.job.pages_read() + 1;
        self.link.reporter.progress(RunView {
            phase: RunPhase::Reading(page),
            ..RunView::idle()
        });
        let step = match self.importer() {
            Ok(importer) => importer.list_page(&mut listed.job).await,
            Err(error) => Err(error),
        };
        match step {
            Ok(false) => self.listing = Some(listed),
            Ok(true) => self.complete_listing(listed),
            Err(error) => self.fail_listing(&error),
        }
    }

    /// The listing is complete: its titles are kept for the run's progress line, and the unimported events are queued.
    fn complete_listing(&mut self, listed: Listed) {
        match finish_listing(&self.store, listed.job.into_events()) {
            Ok(listing) => {
                self.remember_titles(&listing);
                self.queue_listing(&listing);
            }
            Err(error) => self.fail_listing(&error),
        }
    }

    fn remember_titles(&self, listing: &[Listing]) {
        let mut titles = self.link.titles.borrow_mut();
        titles.clear();
        for event in listing {
            titles.insert(event.id, super::rows::title_of(event));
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

    /// A listing that couldn't be read stops the "Import all" that waited for it.
    fn fail_listing(&mut self, error: &ImportError) {
        let reason = self.reason_of(error);
        self.show_stop(reason);
    }

    /// One step of the import-all run: the next queued event, or the end of the run.
    async fn run_step(&mut self) {
        let store = self.store.clone();
        let Some(importer) = self.importer.as_mut() else {
            tracing::error!("the TCG+ run has no importer: it stops");
            self.running = false;
            return;
        };
        if let Some(end) = importer.run_step(&store).await {
            self.running = false;
            self.note_going(match end {
                RunState::Stopped(reason) => RunGoing::after(reason),
                _ => RunGoing::No,
            });
        }
    }
}
