/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:35:24.362434
+ Revised: 	2026/12/22 17:05:55.934810
*/

//! timtapper's JSON backup format. [`parse_backup`] validates a file written by any app version (1 to 5) and
//! returns its events, saying which event, round or game is wrong when it can't; [`export_backup`] writes one.
//! Ported from `backup/json_backup.py`; the messages are the same English sentences, translated in the UI.

mod codes;
mod error;
mod event;
mod event_fields;
mod export;
mod fields;
mod round;
mod tcg;

pub use codes::{CARD_CODE_MAX, SET_CODE_MAX, is_card_code, is_set_code};
pub use error::BackupError;
pub use event::{BackupEvent, MAX_BYTES, parse_backup};
pub use export::export_backup;
pub use round::BackupRound;
pub use tcg::{BackupStanding, EventOrigin, RoundOrigin};

/// The `format` field of every backup.
pub const FORMAT: &str = "timtapper-backup";
/// The version this app writes.
pub const VERSION: u64 = 5;
/// The versions this app reads: a v1 file restores with placement and players unknown; a v4 or older file has no
/// `finished`, which the restore reads from the event's date.
pub const READABLE_VERSIONS: [u64; 5] = [1, 2, 3, 4, VERSION];
pub use timtapper_events::{COUNT_MAX, EVENT_NAME_MAX, ROUNDS_MAX};

/// The most rounds one event may have in a backup file this app reads. It bounds a hostile file, not the app's rule:
/// the app adds rounds only up to [`ROUNDS_MAX`], but an older database may hold more (the Python app had no cap), and
/// every backup the app writes must restore, so a file with more than [`ROUNDS_MAX`] is read up to this bound.
pub const BACKUP_ROUNDS_MAX: usize = 1000;
