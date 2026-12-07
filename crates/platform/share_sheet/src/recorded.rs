/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:40:41.105540
+ Revised: 	2026/12/06 01:12:45.865886
*/

//! Driven builds (feature `test-driver`, never in a release): files are recorded instead of handed to a dialog or
//! share sheet, which a test can't answer, and the rendered tests read what was shared. A test can turn the real
//! hand-over back on, to see the platform's own sheet, dialog or download.

use std::cell::{Cell, RefCell};

thread_local! {
    static SHARED: RefCell<Vec<(String, Vec<u8>)>> = const { RefCell::new(Vec::new()) };
    static REAL: Cell<bool> = const { Cell::new(false) };
}

/// Records `name` and its bytes.
pub fn record(name: &str, bytes: &[u8]) {
    SHARED.with(|s| s.borrow_mut().push((name.to_owned(), bytes.to_vec())));
}

/// Every file shared so far, with its size in bytes, oldest first.
#[must_use]
pub fn shared() -> Vec<(String, usize)> {
    SHARED.with(|s| {
        s.borrow()
            .iter()
            .map(|(name, bytes)| (name.clone(), bytes.len()))
            .collect()
    })
}

/// The bytes of the `index`th file shared, from 0.
#[must_use]
pub fn shared_bytes(index: usize) -> Option<Vec<u8>> {
    SHARED.with(|s| s.borrow().get(index).map(|(_, bytes)| bytes.clone()))
}

/// Where a driven build's shared files go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Handover {
    /// Into the record the tests read (the start).
    Recorded,
    /// To the platform's own sheet, dialog or download.
    Real,
}

/// Whether files go to the platform's own sheet, dialog or download again.
#[must_use]
pub fn real() -> bool {
    REAL.with(Cell::get)
}

/// Sends shared files where `handover` says from now on.
pub fn set_handover(handover: Handover) {
    REAL.with(|r| r.set(handover == Handover::Real));
}
