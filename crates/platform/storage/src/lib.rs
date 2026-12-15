/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:39:26.127310
+ Revised: 	2026/12/15 20:07:21.318880
*/

//! timtapper's SQLite storage. [`SqliteStore`] opens the Python app's database file in place (schema at Alembic
//! revision 0006) and implements the events model's [`timtapper_events::EventStore`]. On the web the same file's
//! bytes live in IndexedDB, where the Python web build kept them (`browser.rs`).

#[cfg(target_arch = "wasm32")]
pub mod browser;
mod event_store;
mod import;
mod keep;
mod leaders;
mod lookup;
mod probes;
mod read;
mod shared;
mod store;
mod write_event;
mod write_leaders;
mod write_round;

pub use import::ImportError;
pub use probes::Write;
pub use shared::SharedStore;
pub use store::{SCHEMA_REVISION, SqliteStore};
