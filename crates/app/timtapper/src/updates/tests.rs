/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 11:16:46.734101
+ Revised: 	2026/12/20 02:24:02.408002
*/

//! The remembered update settings: a saved value is read, a cleared or absent one is nothing, and a malformed one is
//! logged and read as nothing (the default applies), never a silent guess.

use std::cell::RefCell;
use std::collections::HashMap;

use std::path::Path;

use timtapper_ui_shared::{SettingsStore, UpdateTask};
use timtapper_updater::{
    check::Offer,
    install::InstallError,
    release::{AssetLink, Release},
};

use super::actions::{downloading, release_page, stop_then_start};
use super::remembered;

/// A settings store kept in memory.
#[derive(Default)]
struct Memory(RefCell<HashMap<String, String>>);

impl SettingsStore for Memory {
    fn get(&self, key: &str) -> Option<String> {
        self.0.borrow().get(key).cloned()
    }

    fn set(&self, key: &str, value: &str) -> Result<(), String> {
        self.0.borrow_mut().insert(key.into(), value.into());
        Ok(())
    }
}

fn saved(key: &str, value: &str) -> Memory {
    let memory = Memory::default();
    memory.set(key, value).expect("saved");
    memory
}

#[test]
fn a_saved_value_is_read_as_its_type() {
    let memory = saved("update_last_check", "1700000000");
    assert_eq!(remembered::<i64>(&memory, "update_last_check"), Some(1_700_000_000));
    let memory = saved("update_skipped_version", "1.6.1");
    assert_eq!(
        remembered::<semver::Version>(&memory, "update_skipped_version"),
        Some(semver::Version::new(1, 6, 1))
    );
}

#[test]
fn nothing_saved_or_cleared_is_nothing() {
    let memory = Memory::default();
    assert_eq!(remembered::<i64>(&memory, "update_last_check"), None);
    let cleared = saved("update_skipped_version", "");
    assert_eq!(remembered::<semver::Version>(&cleared, "update_skipped_version"), None);
}

#[test]
fn a_malformed_value_is_read_as_nothing() {
    let memory = saved("update_last_check", "yesterday");
    assert_eq!(remembered::<i64>(&memory, "update_last_check"), None);
    let memory = saved("update_skipped_version", "1.6");
    assert_eq!(remembered::<semver::Version>(&memory, "update_skipped_version"), None);
}

#[test]
fn a_second_install_is_refused_only_while_one_is_downloading() {
    let running = UpdateTask::Downloading {
        version: "1.7.0".into(),
        done: 10,
        total: None,
    };
    assert!(downloading(&running));
    assert!(!downloading(&UpdateTask::Idle));
}

#[test]
fn the_background_work_stops_before_the_new_program_starts() {
    let order = RefCell::new(Vec::new());
    let started = stop_then_start(
        Path::new("new.exe"),
        || order.borrow_mut().push("stop"),
        |exe| {
            assert_eq!(exe, Path::new("new.exe"));
            order.borrow_mut().push("start");
            Ok(())
        },
    );
    assert!(started.is_ok());
    assert_eq!(*order.borrow(), ["stop", "start"]);
}

#[test]
fn a_new_program_that_does_not_start_is_reported_after_the_stop() {
    let order = RefCell::new(Vec::new());
    let started = stop_then_start(
        Path::new("new.exe"),
        || order.borrow_mut().push("stop"),
        |_| Err(InstallError("it didn't start".into())),
    );
    assert_eq!(started, Err(InstallError("it didn't start".into())));
    assert_eq!(*order.borrow(), ["stop"]);
}

/// A task of a screen that is left must still run: the updater's tasks are spawned with `spawn_forever`, since Settings
/// is left during a download and a daily check.
mod detached {
    use std::cell::{Cell, RefCell};

    use dioxus::{core::NoOpMutations, core::spawn_forever, prelude::*};
    use futures_channel::oneshot;
    use futures_util::FutureExt;

    static SHOWN: GlobalSignal<bool> = GlobalSignal::new(|| true);

    thread_local! {
        static WAKE: RefCell<Option<oneshot::Receiver<()>>> = const { RefCell::new(None) };
        static RAN: Cell<bool> = const { Cell::new(false) };
    }

    /// A screen that starts a task forever, from its own scope, as the updater's handlers do.
    #[component]
    fn Screen() -> Element {
        use_hook(|| {
            if let Some(wake) = WAKE.with_borrow_mut(Option::take) {
                spawn_forever(async move {
                    if wake.await.is_ok() {
                        RAN.set(true);
                    }
                });
            }
        });
        rsx! { "screen" }
    }

    #[component]
    fn Host() -> Element {
        if SHOWN() {
            rsx! { Screen {} }
        } else {
            rsx! { "left" }
        }
    }

    #[test]
    fn a_task_spawned_forever_still_runs_after_its_screen_is_left() {
        let (wake, woken) = oneshot::channel::<()>();
        WAKE.with_borrow_mut(|slot| *slot = Some(woken));
        let mut dom = VirtualDom::new(Host);
        dom.rebuild_in_place();
        dom.in_runtime(|| *SHOWN.write() = false);
        dom.render_immediate(&mut NoOpMutations);
        assert!(wake.send(()).is_ok(), "the task was dropped with its screen");
        dom.wait_for_work().now_or_never();
        dom.render_immediate(&mut NoOpMutations);
        assert!(RAN.get(), "the task ran to its end");
    }
}

/// An update installed but not restarted into told the person to download it from a page it left blank.
#[test]
fn the_page_to_download_from_by_hand_is_never_blank() {
    let link = |name: &str| AssetLink {
        name: name.into(),
        url: "https://example.invalid/file".into(),
    };
    let page = "https://github.com/Ran-n/timtapper/releases/tag/v9.0.0";
    let offer = Offer {
        release: Release {
            version: semver::Version::new(9, 0, 0),
            page: page.into(),
            assets: Vec::new(),
            prerelease: false,
        },
        asset: link("a"),
        checksum: link("a.b3"),
        signature: link("a.minisig"),
    };
    assert_eq!(release_page(Some(&offer)), page);
    assert_eq!(release_page(None), "https://github.com/Ran-n/timtapper/releases/latest");
}
