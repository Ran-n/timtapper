/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:39:26.127310
+ Revised: 	2026/12/08 12:36:24.277305
*/

//! timtapper's SQLite storage. [`SqliteStore`] opens the Python app's database file in place (schema at Alembic
//! revision 0006) and implements the events model's [`timtapper_events::EventStore`]. On the web the same file's
//! bytes live in IndexedDB, where the Python web build kept them ([`browser`]).

#[cfg(target_arch = "wasm32")]
pub mod browser;
mod event_store;
mod failures;
mod import;
mod leaders;
mod lookup;
mod read;
mod shared;
mod store;
mod write_event;
mod write_leaders;
mod write_round;

pub use failures::Write;
pub use import::ImportError;
pub use shared::SharedStore;
pub use store::{SCHEMA_REVISION, SqliteStore};
