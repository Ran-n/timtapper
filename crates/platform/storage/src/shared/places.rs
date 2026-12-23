/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 04:10:00.000000
+ Revised: 	2026/12/23 04:10:00.000000
*/

//! The stores' places on the shared database (item 55): the Upcoming search's centres, read per call as the other
//! calls do. The writes happen inside the import (`write_imported`), not here.

use timtapper_events::StoreError;

use super::SharedStore;
use crate::store_place::{self, StoreCentre, StorePlace};

impl SharedStore {
    /// The stores the person has played at that have a place, most played first.
    ///
    /// # Errors
    /// [`StoreError::Database`] when the read fails.
    pub fn store_centres(&self) -> Result<Vec<StoreCentre>, StoreError> {
        store_place::centres(&self.store.borrow().conn)
    }

    /// Every stored place, by store name.
    ///
    /// # Errors
    /// [`StoreError::Database`] when the read fails.
    pub fn store_places(&self) -> Result<Vec<StorePlace>, StoreError> {
        store_place::read_all(&self.store.borrow().conn)
    }
}
