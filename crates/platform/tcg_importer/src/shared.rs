/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 15:25:01.330641
+ Revised: 	2026/12/21 15:25:01.330641
*/

//! The store the importer writes to, lent for one synchronous write at a time: the importer never holds it across a
//! network call, so the screens can read and write the store while an import waits for TCG+.

use std::{cell::RefCell, future::Future};

use timtapper_events::{EventStore, StoreError};
use timtapper_storage::SharedStore;

/// A store the importer can borrow for one write, and keep afterwards.
pub trait Shared {
    /// Runs `write` on the store, and returns its result. The store is borrowed only for the call.
    fn with<T>(&self, write: impl FnOnce(&mut dyn EventStore) -> T) -> T;

    /// Keeps the writes made so far (a browser's copy is saved here; elsewhere nothing is left to do).
    ///
    /// # Errors
    /// [`StoreError`] when the writes can't be kept.
    fn keep(&self) -> impl Future<Output = Result<(), StoreError>>;
}

impl<E: EventStore> Shared for RefCell<E> {
    fn with<T>(&self, write: impl FnOnce(&mut dyn EventStore) -> T) -> T {
        let mut store = self.borrow_mut();
        write(&mut *store)
    }

    async fn keep(&self) -> Result<(), StoreError> {
        Ok(())
    }
}

impl Shared for SharedStore {
    fn with<T>(&self, write: impl FnOnce(&mut dyn EventStore) -> T) -> T {
        // a clone shares the one database, and borrows it only for this write
        let mut handle = self.clone();
        write(&mut handle)
    }

    async fn keep(&self) -> Result<(), StoreError> {
        SharedStore::keep(self).await
    }
}
