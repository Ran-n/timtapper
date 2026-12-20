/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:09.040552
+ Revised: 	2026/12/20 00:05:11.042787
*/

//! When to look for new leaders and what is new (`catalog/sync.py`), and the store the catalogue is kept in.

use std::collections::{BTreeMap, BTreeSet};

use crate::{Bundled, Leader, LeaderRecord, is_main_set};

/// Seconds between automatic checks for a new set: one day.
pub const CHECK_INTERVAL_SECS: i64 = 24 * 60 * 60;

/// A check is due: never checked, or checked at least [`CHECK_INTERVAL_SECS`] before `now` (both Unix seconds).
#[must_use]
pub fn is_due(last_checked: Option<i64>, now: i64) -> bool {
    last_checked.is_none_or(|last| now - last >= CHECK_INTERVAL_SECS)
}

/// The set ids out since the catalogue was last synced, sorted.
#[must_use]
pub fn new_sources(known: &BTreeSet<String>, remote: &BTreeSet<String>) -> Vec<String> {
    remote.difference(known).cloned().collect()
}

/// Main sets with no release date yet: synced before Limitless TCG listed them, so worth asking again.
#[must_use]
pub fn undated_main_sets(codes: &[String], releases: &BTreeMap<String, String>) -> Vec<String> {
    let undated: BTreeSet<&String> = codes
        .iter()
        .filter(|c| is_main_set(c) && !releases.contains_key(*c))
        .collect();
    undated.into_iter().cloned().collect()
}

/// How many leaders an update added and changed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Upserted {
    /// Leaders not in the catalogue before.
    pub added: usize,
    /// Leaders whose name, set or colours changed.
    pub updated: usize,
}

/// Where the catalogue is kept: the database on every target.
pub trait LeaderStore {
    /// Why a read or write failed.
    type Error;

    /// Adds new leaders and updates changed ones, creating sets not seen yet and renaming sets whose name changed.
    ///
    /// # Errors
    /// The store's error when the write fails; nothing is changed then.
    fn upsert_leaders(&mut self, records: &[LeaderRecord]) -> Result<Upserted, Self::Error>;

    /// Stores each set's release day, adding sets not seen yet; a set left out keeps its day. Returns how many
    /// changed.
    ///
    /// # Errors
    /// The store's error when the write fails.
    fn set_releases(&mut self, releases: &BTreeMap<String, String>) -> Result<usize, Self::Error>;

    /// Set code to release day, for the sets that have one.
    ///
    /// # Errors
    /// The store's error when the read fails.
    fn release_dates(&self) -> Result<BTreeMap<String, String>, Self::Error>;

    /// Every leader, most-played opponents first so a picker opens on the likely choice, then by name and code.
    ///
    /// # Errors
    /// The store's error when the read fails.
    fn leaders(&self) -> Result<Vec<Leader>, Self::Error>;
}

/// Brings the catalogue up to the list shipped with the app: its leaders and its sets' release days. The app calls it
/// only when that list is due (a newer one than the last installed, or an empty catalogue), so an app update brings
/// new leaders without a download and an online correction survives later starts.
///
/// # Errors
/// The store's error when a write fails.
pub fn install_bundled<S: LeaderStore>(store: &mut S, bundled: &Bundled) -> Result<Upserted, S::Error> {
    let upserted = store.upsert_leaders(&bundled.leaders)?;
    store.set_releases(&bundled.releases)?;
    Ok(upserted)
}
