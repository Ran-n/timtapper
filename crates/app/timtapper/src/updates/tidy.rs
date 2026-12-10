/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 21:51:23.970248
+ Revised: 	2026/12/10 21:51:23.970248
*/

//! At start, what earlier runs of the updater left: downloads, the program an update moved aside, and (Windows) the
//! installed-app record brought to this version.

use timtapper_updater::install;
#[cfg(windows)]
use timtapper_updater::target::VERSION;

/// At start: downloads left by an earlier run, the program an earlier update moved aside, and (Windows) the
/// installed-app record brought to this version.
pub(crate) fn tidy_up() {
    match install::download_folder() {
        Ok(folder) => install::clean_leftovers(&folder),
        Err(err) => tracing::warn!(target: "timtapper::update", %err, "no download folder: leftovers not tidied"),
    }
    #[cfg(not(target_os = "android"))]
    match std::env::current_exe() {
        Ok(exe) => {
            install::clean_old_copies(&exe);
            #[cfg(windows)]
            register(&exe);
        }
        Err(err) => tracing::warn!(target: "timtapper::update", %err, "the program's path is unknown: not tidied"),
    }
}

#[cfg(windows)]
fn register(exe: &std::path::Path) {
    use timtapper_updater::registration::{self, Record};
    let version = match semver::Version::parse(VERSION) {
        Ok(version) => version,
        Err(err) => {
            tracing::error!(target: "timtapper::update", %err, VERSION, "this build's version isn't semver: record not updated");
            return;
        }
    };
    let record = registration::windows::per_user();
    match registration::update(record.as_ref().map(|r| r as &dyn Record), exe, &version) {
        Ok(done) => tracing::info!(target: "timtapper::update", ?done, "installed-app record"),
        Err(err) => tracing::warn!(target: "timtapper::update", %err, "the installed-app record wasn't updated"),
    }
}
