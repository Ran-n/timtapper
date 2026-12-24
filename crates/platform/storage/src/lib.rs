/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:39:26.127310
+ Revised: 	2026/12/25 00:04:27.718579
*/

//! timtapper's SQLite storage. [`SqliteStore`] opens the Python app's database file in place (schema at Alembic
//! revision 0006) and implements the events model's [`timtapper_events::EventStore`]. On the web the same file's
//! bytes live in IndexedDB, where the Python web build kept them (`browser.rs`).

#[cfg(target_arch = "wasm32")]
pub mod browser;
mod event_store;
mod fill_set;
mod import;
mod keep;
mod leaders;
mod listing_cache;
mod lookup;
mod migrate;
mod pair_copy;
mod probes;
mod read;
mod realign;
mod shared;
mod snapshot;
mod standings;
mod store;
mod store_place;
mod user_edit;
mod write_event;
mod write_imported;
mod write_imported_rounds;
mod write_leaders;
mod write_link;
mod write_round;

pub use import::ImportError;
pub use listing_cache::{KeptEvent, KeptTab};
pub use probes::Write;
pub use shared::SharedStore;
pub use store::{SCHEMA_REVISION, SqliteStore};
pub use store_place::{StoreCentre, StorePlace};
