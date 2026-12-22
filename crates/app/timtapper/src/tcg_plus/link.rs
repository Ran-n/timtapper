/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:02:19.004155
+ Revised: 	2026/12/22 16:56:31.376392
*/

//! The owner's link to the screens: what it reports (the run's progress and the expiry flag, through a [`Reporter`]
//! the app backs with signals and a test backs with a record), the canceller of the importer in use, and the titles of
//! the events listed last (for the progress line).

use std::{cell::RefCell, collections::BTreeMap, rc::Rc};

use dioxus::prelude::*;
use timtapper_tcg_importer::Canceller;
use timtapper_ui_tcg_plus::RunView;

/// Where the owner reports what the screens show.
pub trait Reporter {
    /// The run's progress changed.
    fn progress(&self, view: RunView);
    /// TCG+ said the sign-in has expired.
    fn expired(&self);
    /// The sign-in works (a call succeeded, a sign-in was kept, or it was forgotten).
    fn clear_expired(&self);
    /// The single import now running (its event), or none once it has finished.
    fn importing(&self, event: Option<i64>);
}

/// The app's reporter: the two signals every screen reads, created at the app's root so they outlive any screen.
#[derive(Clone, Copy)]
pub struct Signals {
    /// The run's progress, read by every screen.
    pub progress: Signal<RunView>,
    /// Whether TCG+ said the sign-in has expired.
    pub expired: Signal<bool>,
    /// The single import now running, by TCG+ id (none when no single import is running).
    pub importing: Signal<Option<i64>>,
}

impl Reporter for Signals {
    fn progress(&self, view: RunView) {
        let mut progress = self.progress;
        progress.set(view);
    }

    fn expired(&self) {
        let mut flag = self.expired;
        flag.set(true);
    }

    fn clear_expired(&self) {
        let mut flag = self.expired;
        flag.set(false);
    }

    fn importing(&self, event: Option<i64>) {
        let mut importing = self.importing;
        importing.set(event);
    }
}

/// What the owner and the port share.
#[derive(Clone)]
pub struct Link {
    /// Where the owner reports.
    pub reporter: Rc<dyn Reporter>,
    /// The canceller of the importer in use (none before one is built).
    pub canceller: Rc<RefCell<Option<Canceller>>>,
    /// The titles of the events listed last, by TCG+ id.
    pub titles: Rc<RefCell<BTreeMap<i64, String>>>,
}

impl Link {
    /// A link that reports to `reporter`, with nothing built yet.
    #[must_use]
    pub fn new(reporter: Rc<dyn Reporter>) -> Self {
        Self {
            reporter,
            canceller: Rc::new(RefCell::new(None)),
            titles: Rc::new(RefCell::new(BTreeMap::new())),
        }
    }
}
