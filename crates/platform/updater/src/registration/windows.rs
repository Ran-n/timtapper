/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/07 00:23:11.812068
+ Revised: 	2026/12/07 00:23:11.812068
*/

//! The installed-app record in the real registry: the per-user and all-users uninstall keys.

use windows_registry::{CURRENT_USER, Key, LOCAL_MACHINE};

use super::{Record, UNINSTALL_KEY};

/// The per-user record, if the installer made one.
#[must_use]
pub fn per_user() -> Option<RegistryRecord> {
    CURRENT_USER
        .options()
        .read()
        .write()
        .open(UNINSTALL_KEY)
        .ok()
        .map(RegistryRecord)
}

/// The all-users record, writable (the elevated helper only).
#[must_use]
pub fn all_users() -> Option<RegistryRecord> {
    LOCAL_MACHINE
        .options()
        .read()
        .write()
        .open(UNINSTALL_KEY)
        .ok()
        .map(RegistryRecord)
}

/// The all-users record's folder, if there is one (read only: any user may look).
#[must_use]
pub fn all_users_folder() -> Option<String> {
    LOCAL_MACHINE
        .open(UNINSTALL_KEY)
        .ok()?
        .get_string("InstallLocation")
        .ok()
}

/// An installed-app record in the registry.
pub struct RegistryRecord(Key);

impl Record for RegistryRecord {
    fn get(&self, name: &str) -> Option<String> {
        self.0.get_string(name).ok()
    }

    fn set_text(&self, name: &str, value: &str) -> Result<(), String> {
        self.0.set_string(name, value).map_err(|e| format!("{name}: {e}"))
    }

    fn set_number(&self, name: &str, value: u32) -> Result<(), String> {
        self.0.set_u32(name, value).map_err(|e| format!("{name}: {e}"))
    }
}
