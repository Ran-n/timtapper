/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:35:24.362434
+ Revised: 	2026/12/15 12:49:58.459906
*/

//! timtapper's JSON backup format. [`parse_backup`] validates a file written by any app version (1 to 3) and
//! returns its events, saying which event, round or game is wrong when it can't; [`export_backup`] writes one.
//! Ported from `backup/json_backup.py`; the messages are the same English sentences, translated in the UI.

mod codes;
mod error;
mod event;
mod export;
mod fields;
mod round;

pub use codes::{CARD_CODE_MAX, SET_CODE_MAX, is_card_code, is_set_code};
pub use error::BackupError;
pub use event::{BackupEvent, MAX_BYTES, MAX_ROUNDS, parse_backup};
pub use export::export_backup;
pub use round::BackupRound;

/// The `format` field of every backup.
pub const FORMAT: &str = "timtapper-backup";
/// The version this app writes.
pub const VERSION: u64 = 3;
/// The versions this app reads: a v1 file restores with placement and players unknown.
pub const READABLE_VERSIONS: [u64; 3] = [1, 2, VERSION];
pub use timtapper_events::{COUNT_MAX, EVENT_NAME_MAX};
