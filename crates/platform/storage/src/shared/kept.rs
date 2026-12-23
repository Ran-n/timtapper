/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 23:32:07.267128
+ Revised: 	2026/12/23 00:14:26.307014
*/

//! The kept TCG+ list on the shared database (item 35): read, replaced per tab, and forgotten on sign-out. Each call
//! borrows the store only for itself, as the other calls do.

use timtapper_events::StoreError;

use super::SharedStore;
use crate::listing_cache::{self, KeptTab};

impl SharedStore {
    /// The kept tab `tab` (TCG+'s `selected_tab`: 1 entered, 3 past events); empty when nothing is kept for it.
    ///
    /// # Errors
    /// [`StoreError::Database`] when the read fails.
    pub fn kept_tab(&self, tab: u8) -> Result<KeptTab, StoreError> {
        listing_cache::read_tab(&self.store.borrow().conn, tab)
    }

    /// Replaces the kept tab `tab` whole with `kept` (its events, TCG+'s total and the read time, which must be given).
    ///
    /// # Errors
    /// [`StoreError::Database`] when the write fails; nothing is changed then.
    pub fn replace_kept_tab(&self, tab: u8, kept: &KeptTab) -> Result<(), StoreError> {
        listing_cache::replace_tab(&mut self.store.borrow_mut().conn, tab, kept)
    }

    /// Forgets the whole kept list (sign-out).
    ///
    /// # Errors
    /// [`StoreError::Database`] when the delete fails.
    pub fn clear_kept_list(&self) -> Result<(), StoreError> {
        listing_cache::clear(&mut self.store.borrow_mut().conn)
    }
}
