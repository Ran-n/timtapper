/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:20.411160
+ Revised: 	2026/12/05 21:44:40.935920
*/

//! Keeping timtapper's leader catalogue current: downloading leaders, set ids, release days and card images
//! ([`HttpSource`]), keeping new leaders' portraits ([`PortraitFolder`]), and the update and daily check
//! ([`Updater`]). Parsing and the rules live in `timtapper-catalog`; this crate does the I/O.

mod check;
mod portraits;
mod source;
mod sync;

pub use check::{CheckOutcome, CheckState};
#[cfg(target_arch = "wasm32")]
pub use portraits::BrowserPortraits;
#[cfg(not(target_arch = "wasm32"))]
pub use portraits::DirPortraits;
pub use portraits::PortraitFolder;
pub use source::{CatalogSource, Endpoints, HttpSource};
pub use sync::{PORTRAIT_DOWNLOADS, SyncError, SyncResult, Updater};
