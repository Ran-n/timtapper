/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:02:20.172109
+ Revised: 	2026/12/22 19:45:41.596557
*/

//! The Bandai TCG+ screens (TODO 46, step 8): the Settings section, Events › "From TCG+" (the list and the import
//! run), the entry button, and the live refresh of a running event. The app supplies the work through
//! [`TcgPlusPort`]; without one (the web) nothing shows.

mod account;
mod entry;
mod front_override;
mod labels;
mod live;
mod port;
mod remember;
mod rows;
mod screen;
mod section;

use dioxus::prelude::*;

pub use entry::TcgPlusEntry;
#[cfg(feature = "test-driver")]
pub use front_override::set_front;
pub use labels::{live_text, progress_line};
pub use live::{LIVE_EVERY, LiveWatch};
pub use port::{
    Account, LiveNotices, LiveUpdate, PairedWith, RememberEmail, RunPhase, RunView, TcgPlusPort, TcgRow, port,
};
pub use screen::TcgPlusScreen;
pub use section::TcgPlusSection;

/// The screens' stylesheet; the shell loads it up front.
pub const TCG_PLUS_CSS: Asset = asset!("/assets/tcg_plus.css");
