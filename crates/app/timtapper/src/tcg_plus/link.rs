/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:02:19.004155
+ Revised: 	2026/12/21 16:10:30.919378
*/

//! The screens' link to the owner's state: the run's progress and the expiry flag (signals the screens read), the
//! canceller of the importer in use, and the titles of the listed events (for the progress line).

use std::{cell::RefCell, collections::BTreeMap, rc::Rc};

use dioxus::prelude::*;
use timtapper_tcg_importer::Canceller;
use timtapper_ui_tcg_plus::RunView;

/// What the owner and the port share.
#[derive(Clone)]
pub struct Link {
    /// The run's progress, read by every screen.
    pub progress: Signal<RunView>,
    /// Whether TCG+ said the sign-in has expired.
    pub expired: Signal<bool>,
    /// The canceller of the importer in use (none before one is built).
    pub canceller: Rc<RefCell<Option<Canceller>>>,
    /// The titles of the events listed last, by TCG+ id.
    pub titles: Rc<RefCell<BTreeMap<i64, String>>>,
}

impl Link {
    /// A link with the given signals and nothing built yet.
    #[must_use]
    pub fn new(progress: Signal<RunView>, expired: Signal<bool>) -> Self {
        Self {
            progress,
            expired,
            canceller: Rc::new(RefCell::new(None)),
            titles: Rc::new(RefCell::new(BTreeMap::new())),
        }
    }
}
