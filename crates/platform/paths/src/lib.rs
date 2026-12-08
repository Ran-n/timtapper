/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:35:25.617542
+ Revised: 	2026/12/08 06:36:16.996311
*/

//! Where the app keeps its files.
//!
//! - Windows: `%APPDATA%\Breren\timtapper\data`, Breren being the publisher. The Python (Flet) app and the first
//!   Rust builds kept it in `%APPDATA%\Your Company\Timtapper\data` (Flet's Windows runner names no company, so
//!   Flutter's `path_provider` used its template default); [`prepare`] moves that folder once, at the first start
//!   after the upgrade, and the app uses the old one for a run whose move failed ([`DataDir::Legacy`]).
//! - Android: the app's files folder (`Context.getFilesDir()`) + `data`, as Flet's `getApplicationSupportDirectory`.
//! - Elsewhere (development on Linux or macOS): `~/.timtapper`, the Python app's own fallback.
//!
//! `TIMTAPPER_DATA_DIR` overrides all of them (tests, timing runs, a portable copy).

#[cfg(target_os = "android")]
mod android;
pub mod migrate;
mod resolve;

pub use migrate::{MigrateError, Migration};
pub use resolve::{
    DB_FILENAME, DataDir, Env, OVERRIDE_ENV, PathError, data_dir, data_dir_from, db_path, legacy_dir, prepare,
    prepare_from, python_settings, python_settings_from,
};
