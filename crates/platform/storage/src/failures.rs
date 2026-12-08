/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/08 12:36:24.220470
+ Revised: 	2026/12/08 12:36:24.220470
*/

//! Writes a test makes fail, so the UI crates' tests can show what a person sees when the database refuses a change
//! (feature `test-failures`, never in the app). [`SharedStore::fail_next`](crate::SharedStore::fail_next) queues an
//! error for a kind of write; the next such write answers it and changes nothing.

#[cfg(feature = "test-failures")]
use std::{cell::RefCell, rc::Rc};

#[cfg(feature = "test-failures")]
use timtapper_events::StoreError;

/// A kind of write the screens make.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Write {
    /// A new event.
    CreateEvent,
    /// A change to an event's fields.
    UpdateEvent,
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
}

/// The errors queued for the next writes of each kind, shared by every clone of the store.
#[cfg(feature = "test-failures")]
#[derive(Clone, Default)]
pub(crate) struct Failures(Rc<RefCell<Vec<(Write, StoreError)>>>);

#[cfg(feature = "test-failures")]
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
