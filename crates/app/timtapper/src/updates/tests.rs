/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 11:16:46.734101
+ Revised: 	2026/12/27 14:04:01.315127
*/

//! The remembered update settings: a saved value is read, a cleared or absent one is nothing, and a malformed one is
//! logged and read as nothing (the default applies), never a silent guess.

use std::cell::RefCell;
use std::collections::HashMap;

use std::path::Path;

use timtapper_ui_shared::{SettingsStore, UpdateError, UpdateState, UpdateStatus, UpdateTask};
use timtapper_updater::install::InstallError;
use timtapper_updater::target::{Abi, Target};

use super::actions::{downloading, restart_failed, stop_then_start};
use super::{Why, answered_by, check_failed, initial_state, remembered, skipped_version, updates_itself};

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
fn a_copy_that_cannot_open_newer_data_skips_no_version() {
    let memory = saved("update_skipped_version", "1.6.1");
    let mut state = initial_state(None, &memory);
    assert_eq!(skipped_version(&state, &memory), Some(semver::Version::new(1, 6, 1)));
    state.newer_data = true;
    assert_eq!(skipped_version(&state, &memory), None);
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
fn google_plays_copy_starts_no_updater_and_says_who_updates_it() {
    let play = Some(Target::AndroidPlay);
    assert!(!updates_itself(play), "no schedule, no watch, no tidy-up, no check");
    assert_eq!(initial_state(play, &Memory::default()).status, UpdateStatus::GooglePlay);
    assert!(!updates_itself(None), "a build from source");
    for target in [Target::Windows, Target::Android(Abi::Arm64)] {
        assert!(updates_itself(Some(target)));
        assert_eq!(
            initial_state(Some(target), &Memory::default()).status,
            UpdateStatus::NotChecked
        );
    }
}

#[test]
fn a_failed_check_is_shown_to_whoever_waits_for_it_and_keeps_a_known_offer() {
    let after = |why, status| {
        let mut state = initial_state(Some(Target::Windows), &Memory::default());
        state.status = status;
        check_failed(&mut state, Vec::new(), why);
        state
    };
    for why in [Why::Asked, Why::NewerData] {
        let state = after(why, UpdateStatus::Checking);
        assert_eq!(state.error, Some(UpdateError::Check { reasons: Vec::new() }), "{why:?}");
        assert_eq!(state.status, UpdateStatus::Failed { reasons: Vec::new() });
    }
    assert_eq!(
        after(Why::Scheduled, UpdateStatus::Checking).error,
        None,
        "nobody waits for it"
    );
    let offer = UpdateStatus::Available {
        version: "9.0.0".into(),
        at: "10:00".into(),
    };
    assert_eq!(after(Why::Asked, offer.clone()).status, offer);
}

#[test]
fn a_check_already_running_answers_the_schedule_and_a_second_press_only() {
    for why in [Why::Asked, Why::Scheduled, Why::NewerData] {
        assert!(!answered_by(None, why), "nothing runs: {why:?}");
        assert!(answered_by(Some(why), why), "{why:?}");
        assert!(answered_by(Some(why), Why::Scheduled));
    }
    assert!(
        !answered_by(Some(Why::Scheduled), Why::NewerData),
        "nothing is skipped now"
    );
    assert!(!answered_by(Some(Why::Scheduled), Why::Asked), "a failure is shown now");
}

#[test]
fn a_second_install_is_refused_only_while_one_is_downloading() {
    let running = UpdateTask::Downloading {
        version: "1.7.0".into(),
        done: 10,
        total: None,
    };
    assert!(downloading(&running));
    assert!(downloading(&UpdateTask::Installing {
        version: "1.7.0".into()
    }));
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
/// is left during a download and an automatic check.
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
fn a_program_that_will_not_start_leaves_the_update_installed_and_says_why() {
    let mut state = UpdateState {
        version: "2.3.1".into(),
        status: UpdateStatus::Available {
            version: "2.3.2".into(),
            at: "10:00".into(),
        },
        task: UpdateTask::Installed {
            version: "2.3.2".into(),
        },
        automatic: true,
        hidden: None,
        newer_data: false,
        error: None,
    };
    restart_failed(&mut state, "the connection failed".into());
    assert_eq!(
        state.task,
        UpdateTask::Installed {
            version: "2.3.2".into()
        }
    );
    assert_eq!(
        state.error,
        Some(UpdateError::Restart {
            version: "2.3.2".into(),
            reason: "the connection failed".into(),
        })
    );
}
