/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 15:07:09.681265
+ Revised: 	2026/12/23 02:35:09.188214
*/

//! The import queue: the TCG+ ids still to import, in order. The app keeps it where its settings are kept, so it
//! survives a restart.

/// Where the queue is kept.
pub trait Queue {
    /// The queued ids, in order; none when nothing is queued.
    fn load(&self) -> Vec<i64>;
    /// Keeps `ids` as the whole queue.
    ///
    /// # Errors
    /// The device couldn't keep it; the text says why (for the log).
    fn save(&self, ids: &[i64]) -> Result<(), String>;
    /// The TCG+ ids set aside to be checked (they may already be stored by hand), in order.
    fn load_check(&self) -> Vec<i64>;
    /// Keeps `ids` as the whole check list.
    ///
    /// # Errors
    /// The device couldn't keep it; the text says why (for the log).
    fn save_check(&self, ids: &[i64]) -> Result<(), String>;
}

/// The ids as one text, comma-separated, for a text store.
#[must_use]
pub fn encode_ids(ids: &[i64]) -> String {
    ids.iter().map(i64::to_string).collect::<Vec<_>>().join(",")
}

/// The ids a text holds. An entry that isn't a number is logged and skipped.
#[must_use]
pub fn decode_ids(text: &str) -> Vec<i64> {
    text.split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .filter_map(|part| {
            part.parse()
                .inspect_err(|_| tracing::warn!(target: crate::LOG, "a queued id is not a number"))
                .ok()
        })
        .collect()
}
