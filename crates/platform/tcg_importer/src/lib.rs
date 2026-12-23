/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 15:07:09.604929
+ Revised: 	2026/12/23 05:00:27.526482
*/

//! Bandai TCG+ events, gathered by the client and stored: the player's list (marked where already stored),
//! one import or refresh, and the "import all" run: a persisted queue, one event at a time, paced by the client,
//! resumable after a stop, and cancellable. Mapping is in `timtapper-tcg-import`; this crate does the I/O and the
//! store writes, never holding the store across a network call.

mod adapt;
mod ask;
mod browse;
mod entry;
mod error;
mod gather;
mod importer;
mod list;
mod queue;
mod run;
mod save;
mod search;
mod shared;
mod today;
mod token;

/// The log target of every line this crate writes.
pub(crate) const LOG: &str = "timtapper::tcg_import";

pub use ask::{ImportAnswer, MergeCandidate, MergeChoice};
pub use browse::{finish_listing, possible_twins};
pub use error::ImportError;
pub use gather::gather;
pub use importer::{Canceller, Imported, Importer, Progress, RunState};
pub use list::{Cursor, Listing, ListingJob, PageRead};
pub use queue::{Queue, decode_ids, encode_ids};
pub use search::Found;
pub use shared::Shared;
pub use timtapper_tcg_import::ImportReason;
pub use token::{TokenVault, connect};
