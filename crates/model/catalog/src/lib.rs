/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:06.543416
+ Revised: 	2026/12/23 02:16:33.414824
*/

//! timtapper's leader catalogue: leaders and sets, searching them, the set an event was played in, reading the card
//! and set lists the catalogue is updated from, portraits, and the card colours every leader is drawn in. Pure: the
//! downloads live in `timtapper-catalog-fetch`, the tables in `timtapper-storage`.

mod codes;
mod colors;
mod day;
mod html;
mod leader;
pub mod limitless;
pub mod official;
pub mod optcgapi;
pub mod portrait;
mod record;
mod sets;
mod stage;
mod sync;

pub use codes::{clean_name, is_card_code, is_set_code, set_code_of};
pub use colors::{CARD_COLORS, UNKNOWN_COLOR, leader_hues, rgb};
pub use day::{day_from_parts, day_from_unix, is_iso_day, stamp_from_unix};
pub use html::table_rows;
pub use leader::{Leader, LeaderFilter, STAND_IN_NAME, filter_leaders, search, stand_in};
pub use record::{Bundled, LeaderRecord};
pub use sets::{is_main_set, set_codes, set_on, sort_set_codes};
pub use stage::{STAGE_PREFIXES, parse_stage_label, stage_count, stage_label, stage_label_on, stage_on};
pub use sync::{CHECK_INTERVAL_SECS, LeaderStore, Upserted, install_bundled, is_due, new_sources, undated_main_sets};

/// The catalogue's sources could not be reached or gave unusable data.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CatalogError {
    /// The request failed: offline, timed out, or an HTTP error status.
    #[error("download failed: {0}")]
    Network(String),
    /// The answer wasn't what the parser expects.
    #[error("unusable data: {0}")]
    Invalid(String),
}
