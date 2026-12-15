/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 11:16:46.734101
+ Revised: 	2026/12/15 11:36:56.408127
*/

//! The remembered update settings: a saved value is read, a cleared or absent one is nothing, and a malformed one is
//! logged and read as nothing (the default applies), never a silent guess.

use std::cell::RefCell;
use std::collections::HashMap;

use std::path::Path;

use timtapper_ui_shared::{SettingsStore, UpdateTask};
use timtapper_updater::install::InstallError;

use super::actions::{downloading, stop_then_start};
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
