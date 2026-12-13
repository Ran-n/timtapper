/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:22.240194
+ Revised: 	2026/12/13 19:45:04.749093
*/

//! Small remembered values (the leader check's state now; every setting later): text by key, kept in
//! `<data>/settings.json` on Windows and Android, in the browser's local storage on the web. Each change is written
//! at once, whole.

pub mod legacy;
#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(target_arch = "wasm32")]
mod web;

#[cfg(not(target_arch = "wasm32"))]
pub use native::Prefs;
#[cfg(target_arch = "wasm32")]
pub use web::Prefs;

/// The key the language chosen in Settings is kept under (`"en"`, `"es"` or `"gl"`).
pub const LANGUAGE: &str = "lang";
/// The key the leader check's last run is kept under (Unix seconds).
pub const LEADERS_CHECKED: &str = "leaders_checked";
/// The key the set ids of the last leader update are kept under (comma-joined).
pub const LEADER_SOURCES: &str = "leader_sources";
/// The key the theme chosen in Settings is kept under (`"gruvbox"`, `"nord"`…).
pub const THEME: &str = "theme";
/// The key the theme mode is kept under (`"system"`, `"light"` or `"dark"`).
pub const THEME_MODE: &str = "theme_mode";
/// The key the last tab shown is kept under (`"events"`, `"stats"`, `"simulator"` or `"settings"`).
pub const TAB: &str = "tab";
/// The key the rank simulator's field size is kept under (digits).
pub const SIMULATOR_PLAYERS: &str = "simulator_players";
/// The key the rank simulator's record is kept under (`"<wins>-<losses>"`).
pub const SIMULATOR_RECORD: &str = "simulator_record";
