/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:22.576499
+ Revised: 	2026/12/05 21:44:42.316510
*/

//! Preferences in the browser's local storage, under `timtapper.<key>`.

/// Text values by key, kept in local storage.
#[derive(Debug, Clone, Default)]
pub struct Prefs;

fn storage() -> Result<web_sys::Storage, String> {
    web_sys::window()
        .ok_or("no browser window")?
        .local_storage()
        .map_err(|e| format!("{e:?}"))?
        .ok_or_else(|| "the browser offers no local storage".to_owned())
}

impl Prefs {
    /// This browser's values.
    ///
    /// # Errors
    /// The browser offers no local storage (a private window may not).
    pub fn open() -> Result<Self, String> {
        storage().map(|_| Self)
    }

    /// The value under `key`.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<String> {
        storage().ok()?.get_item(&format!("timtapper.{key}")).ok()?
    }

    /// Keeps `value` under `key`.
    ///
    /// # Errors
    /// The browser refused the write (storage full or blocked).
    pub fn set(&mut self, key: &str, value: &str) -> Result<(), String> {
        storage()?
            .set_item(&format!("timtapper.{key}"), value)
            .map_err(|e| format!("{e:?}"))
    }
}
