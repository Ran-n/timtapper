/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:02:20.172109
+ Revised: 	2026/12/27 06:08:11.492709
*/

//! The Bandai TCG+ screens (TODO 46, step 8): the Settings section, Events › "From TCG+" (the list and the import
//! run), the entry button, and the live refresh of a running event. The app supplies the work through
//! [`TcgPlusPort`]; without one (the web) nothing shows.

mod account;
mod catch_up;
mod driver;
mod entry;
mod entry_panel;
mod follow;
mod front_override;
mod hold;
mod keep_running;
mod labels;
mod live;
mod merge;
mod merge_copy;
mod older;
mod port;
mod remember;
mod retry;
mod rows;
mod schedule;
mod screen;
mod section;
mod stale;
mod tabs;
mod upcoming;
mod upcoming_tab;
mod withdraw_panel;

use dioxus::prelude::*;

pub use entry::TcgPlusEntry;
pub use follow::{Following, use_live_follower};
#[cfg(feature = "test-driver")]
pub use front_override::set_front;
pub use keep_running::WorkNote;
pub use labels::{live_text, progress_line};
pub use live::{LIVE_EVERY, LiveWatch};
pub use merge_copy::{MergeCopyPanel, UndoCopyMerge};
pub use port::{
    Account, ImportAnswer, ListingView, LiveNotices, LiveUpdate, MergeOption, MergeQuestion, PairedWith, PreviewLine,
    RememberEmail, RunPhase, RunView, TcgPlusPort, TcgRow, port,
};
pub use screen::TcgPlusScreen;
pub use section::TcgPlusSection;
pub use tabs::{MINE, UPCOMING};
pub use upcoming::{Centre, Price, RADII, UpcomingRow, UpcomingState, UpcomingView};

/// The screens' stylesheet; the shell loads it up front.
pub const TCG_PLUS_CSS: Asset = asset!("/assets/tcg_plus.css");
