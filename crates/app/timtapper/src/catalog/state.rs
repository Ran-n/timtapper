/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 12:42:13.372367
+ Revised: 	2026/12/25 00:04:26.306819
*/

//! The daily check's state, remembered in the settings: the time of the last check, the set list it saw and the
//! portrait retries left. A value that doesn't read counts as never checked, so the next check runs.

use timtapper_catalog_fetch::CheckState;
use timtapper_prefs::{LEADER_PORTRAIT_RETRIES, LEADER_SOURCES, LEADERS_CHECKED, LEADERS_RESYNC};
use timtapper_ui_shared::SettingsStore;

/// The check's state as last remembered; a value that doesn't read is logged and treated as never checked.
pub(super) fn recall(settings: &dyn SettingsStore) -> CheckState {
    let checked = settings.get(LEADERS_CHECKED).and_then(|v| {
        let parsed = v.parse::<i64>().ok();
        if parsed.is_none() {
            tracing::warn!(value = %v, "ignoring a malformed leader check time");
        }
        parsed
    });
    let sources = settings
        .get(LEADER_SOURCES)
        .map(|v| v.split(',').filter(|s| !s.is_empty()).map(str::to_owned).collect())
        .unwrap_or_default();
    let portrait_retries = settings.get(LEADER_PORTRAIT_RETRIES).map_or(0, |v| {
        v.parse().unwrap_or_else(|_| {
            tracing::warn!(value = %v, "ignoring a malformed portrait retry count");
            0
        })
    });
    let resync = settings.get(LEADERS_RESYNC).as_deref() == Some("1");
    CheckState {
        checked,
        sources,
        portrait_retries,
        resync,
    }
}

pub(super) fn remember(settings: &dyn SettingsStore, state: &CheckState) -> Result<(), String> {
    let sources: Vec<&str> = state.sources.iter().map(String::as_str).collect();
    settings.set(LEADER_SOURCES, &sources.join(","))?;
    settings.set(LEADER_PORTRAIT_RETRIES, &state.portrait_retries.to_string())?;
    settings.set(LEADERS_RESYNC, if state.resync { "1" } else { "0" })?;
    // last: a write refused before it leaves the check due
    if let Some(checked) = state.checked {
        settings.set(LEADERS_CHECKED, &checked.to_string())?;
    }
    Ok(())
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use std::{cell::RefCell, collections::BTreeMap};

    use timtapper_catalog_fetch::CheckState;
    use timtapper_ui_shared::SettingsStore;

    use super::{recall, remember};

    #[derive(Default)]
    struct Memory(RefCell<BTreeMap<String, String>>);

    /// Settings that refuse to keep the set list.
    #[derive(Default)]
    struct NoSources(Memory);

    impl SettingsStore for NoSources {
        fn get(&self, key: &str) -> Option<String> {
            self.0.get(key)
        }

        fn set(&self, key: &str, value: &str) -> Result<(), String> {
            if key == timtapper_prefs::LEADER_SOURCES {
                return Err("refused".into());
            }
            self.0.set(key, value)
        }
    }

    #[test]
    fn a_state_only_half_kept_leaves_the_check_due() {
        let settings = NoSources::default();
        let state = CheckState {
            checked: Some(1_800_000_000),
            ..CheckState::default()
        };
        assert!(remember(&settings, &state).is_err());
        assert_eq!(recall(&settings).checked, None);
    }

    impl SettingsStore for Memory {
        fn get(&self, key: &str) -> Option<String> {
            self.0.borrow().get(key).cloned()
        }

        fn set(&self, key: &str, value: &str) -> Result<(), String> {
            self.0.borrow_mut().insert(key.into(), value.into());
            Ok(())
        }
    }

    #[test]
    fn state_round_trips_through_settings_and_bad_values_read_as_never() {
        let settings = Memory::default();
        let state = CheckState {
            checked: Some(1_800_000_000),
            sources: ["OP-01".to_owned(), "ST-01".to_owned()].into(),
            portrait_retries: 2,
            resync: true,
        };
        remember(&settings, &state).expect("written");
        assert_eq!(recall(&settings), state);
        settings
            .set(timtapper_prefs::LEADERS_CHECKED, "yesterday")
            .expect("written");
        settings.set(timtapper_prefs::LEADER_SOURCES, "").expect("written");
        settings
            .set(timtapper_prefs::LEADER_PORTRAIT_RETRIES, "many")
            .expect("written");
        settings.set(timtapper_prefs::LEADERS_RESYNC, "yes").expect("written");
        assert_eq!(recall(&settings), CheckState::default());
    }
}
