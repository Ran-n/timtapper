/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 21:51:23.970248
+ Revised: 	2026/12/15 13:51:15.463740
*/

//! At start, what earlier runs of the updater left: downloads, the program an update moved aside, and (Windows) the
//! installed-app record brought to this version.

use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use timtapper_updater::install;
#[cfg(windows)]
use timtapper_updater::target::VERSION;

/// Runs [`tidy_up`] on its own thread, registered with the lifecycle, so the window never waits for its file and
/// registry work. Quitting waits for it like any other work (it is short), and names it if it is cut off.
pub(crate) fn tidy_in_background() {
    let stop = Arc::new(AtomicBool::new(false));
    let task = timtapper_lifecycle::global().register("update tidy", stop);
    let started = std::thread::Builder::new()
        .name("timtapper-update-tidy".into())
        .spawn(move || {
            let _task = task;
            tidy_up();
        });
    if let Err(err) = started {
        tracing::error!(target: "timtapper::update", %err, "no thread to tidy up the updater's leftovers");
    }
}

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
