/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/20 02:33:40.366309
+ Revised: 	2026/12/20 02:33:40.366309
*/

//! Stand-ins the catalogue's tests share: settings in memory, settings that refuse one key, and a database with
//! the leaders a start found.

use std::cell::RefCell;
use std::collections::HashMap;

use timtapper_catalog::{LeaderRecord, LeaderStore};
use timtapper_storage::SharedStore;
use timtapper_ui_shared::SettingsStore;

use super::bundled;

/// Settings kept in memory.
#[derive(Default)]
pub struct Memory(RefCell<HashMap<String, String>>);

impl SettingsStore for Memory {
    fn get(&self, key: &str) -> Option<String> {
        self.0.borrow().get(key).cloned()
    }

    fn set(&self, key: &str, value: &str) -> Result<(), String> {
        self.0.borrow_mut().insert(key.into(), value.into());
        Ok(())
    }
}

/// Settings in memory that refuse every write of one key, as a browser with a full quota does.
pub struct Refusing {
    pub inner: Memory,
    pub key: Option<&'static str>,
}

impl SettingsStore for Refusing {
    fn get(&self, key: &str) -> Option<String> {
        self.inner.get(key)
    }

    fn set(&self, key: &str, value: &str) -> Result<(), String> {
        if self.key == Some(key) {
            return Err("quota full".into());
        }
        self.inner.set(key, value)
    }
}

/// An empty database, as a first start makes it.
pub fn empty_store() -> SharedStore {
    SharedStore::new(timtapper_storage::SqliteStore::create_in_memory().expect("a fresh database"))
}

/// A database as the Python app's 1.5.0 left it: five leaders, with the names Python gave them and no stamp saved.
pub fn python_store() -> SharedStore {
    let mut store = empty_store();
    let renamed: Vec<LeaderRecord> = bundled()
        .expect("parses")
        .leaders
        .into_iter()
        .take(5)
        .map(|l| LeaderRecord {
            name: format!("Python {}", l.code),
            ..l
        })
        .collect();
    store.upsert_leaders(&renamed).expect("written");
    store
}

/// A database as 2.3.1 left it: the bundled list with one leader corrected online, and no stamp saved. Returns the
/// corrected leader's code and name.
pub fn corrected_store() -> (SharedStore, String, String) {
    let mut store = empty_store();
    run(super::install_if_due(&mut store, &Memory::default())).expect("installed");
    let first = bundled().expect("parses").leaders.remove(0);
    let corrected = LeaderRecord {
        name: "Corrected online".into(),
        ..first.clone()
    };
    store
        .upsert_leaders(std::slice::from_ref(&corrected))
        .expect("corrected");
    (store, first.code, corrected.name)
}

/// Runs a start's future to its end: the install never waits on anything that isn't ready (the store keeps in memory
/// here), so it is polled once.
pub fn run<T>(future: impl std::future::Future<Output = T>) -> T {
    use futures_util::FutureExt;
    future.now_or_never().expect("ready")
}
