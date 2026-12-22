/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/08 12:36:24.220470
+ Revised: 	2026/12/22 17:06:05.244070
*/

//! What the UI crates' tests can do to the shared store (feature `test-probes`, never in the app): make a write fail,
//! so they show what a person sees when the database refuses a change
//! (`SharedStore::fail_next` queues an error for a kind of write; the next such
//! write answers it and changes nothing), and count the catalogue reads
//! (`SharedStore::leader_reads`).

#[cfg(feature = "test-probes")]
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

#[cfg(feature = "test-probes")]
use timtapper_events::StoreError;

/// A kind of write the screens make.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Write {
    /// A new event.
    CreateEvent,
    /// A change to an event's fields.
    UpdateEvent,
    /// The day rule finishing past events.
    FinishPastEvents,
    /// An event deleted.
    DeleteEvent,
    /// A new round.
    AddRound,
    /// A change to a round.
    UpdateRound,
    /// A change to one game of a best of 3.
    UpdateGame,
    /// A round deleted.
    DeleteRound,
    /// The leader catalogue written (the bundled list or a sync).
    Leaders,
    /// An event gathered from TCG+ created or refreshed.
    ImportEvent,
    /// A round's standings table saved.
    Standings,
    /// The database kept after a change (the save a browser or file store makes).
    Keep,
}

/// The errors queued for the next writes of each kind, shared by every clone of the store.
#[cfg(feature = "test-probes")]
#[derive(Clone, Default)]
pub(crate) struct Failures(Rc<RefCell<Vec<(Write, StoreError)>>>);

#[cfg(feature = "test-probes")]
impl Failures {
    pub(crate) fn push(&self, write: Write, error: StoreError) {
        self.0.borrow_mut().push((write, error));
    }

    /// The error queued first for `write`, taken off the queue; `Ok` when none is.
    pub(crate) fn check(&self, write: Write) -> Result<(), StoreError> {
        let mut queue = self.0.borrow_mut();
        match queue.iter().position(|(kind, _)| *kind == write) {
            Some(at) => Err(queue.remove(at).1),
            None => Ok(()),
        }
    }
}

/// How many times the leader catalogue was read, shared by every clone of the store.
#[cfg(feature = "test-probes")]
#[derive(Clone, Default)]
pub(crate) struct Reads(Rc<Cell<usize>>);

#[cfg(feature = "test-probes")]
impl Reads {
    pub(crate) fn note(&self) {
        self.0.set(self.0.get() + 1);
    }

    pub(crate) fn count(&self) -> usize {
        self.0.get()
    }
}
