/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:02:19.577928
+ Revised: 	2026/12/23 02:35:08.566119
*/

//! The import queue, kept in the settings: the TCG+ ids still to import, in order. A value that isn't a list of numbers
//! is logged and read as an empty queue (never a crash); the next save replaces it.

use std::rc::Rc;

use timtapper_prefs::{TCG_PLUS_CHECK, TCG_PLUS_QUEUE};
use timtapper_tcg_importer::{Queue, encode_ids};
use timtapper_ui_shared::SettingsStore;

/// The queue in the app's settings.
pub struct PrefsQueue {
    settings: Rc<dyn SettingsStore>,
}

impl PrefsQueue {
    /// The queue kept in `settings`.
    #[must_use]
    pub fn new(settings: Rc<dyn SettingsStore>) -> Self {
        Self { settings }
    }
}

impl Queue for PrefsQueue {
    fn load(&self) -> Vec<i64> {
        let Some(text) = self.settings.get(TCG_PLUS_QUEUE) else {
            return Vec::new();
        };
        parse_strict(&text).unwrap_or_else(|| {
            tracing::warn!(target: "timtapper::tcg_import", "the TCG+ import queue is unreadable: starting it empty");
            Vec::new()
        })
    }

    fn save(&self, ids: &[i64]) -> Result<(), String> {
        self.settings.set(TCG_PLUS_QUEUE, &encode_ids(ids))
    }

    fn load_check(&self) -> Vec<i64> {
        let Some(text) = self.settings.get(TCG_PLUS_CHECK) else {
            return Vec::new();
        };
        parse_strict(&text).unwrap_or_else(|| {
            tracing::warn!(target: "timtapper::tcg_import", "the TCG+ check list is unreadable: starting it empty");
            Vec::new()
        })
    }

    fn save_check(&self, ids: &[i64]) -> Result<(), String> {
        self.settings.set(TCG_PLUS_CHECK, &encode_ids(ids))
    }
}

/// The ids a text holds, or `None` when any part is not a number (the whole value is refused, not patched).
#[must_use]
pub fn parse_strict(text: &str) -> Option<Vec<i64>> {
    if text.trim().is_empty() {
        return Some(Vec::new());
    }
    text.split(',').map(|part| part.trim().parse().ok()).collect()
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::BTreeMap;
    use std::rc::Rc;

    use timtapper_prefs::TCG_PLUS_QUEUE;
    use timtapper_tcg_importer::Queue;
    use timtapper_ui_shared::SettingsStore;

    use super::{PrefsQueue, parse_strict};

    /// Settings held in memory: what a reopened app would read back.
    #[derive(Default)]
    struct Held(RefCell<BTreeMap<String, String>>);

    impl SettingsStore for Held {
        fn get(&self, key: &str) -> Option<String> {
            self.0.borrow().get(key).cloned()
        }

        fn set(&self, key: &str, value: &str) -> Result<(), String> {
            self.0.borrow_mut().insert(key.to_owned(), value.to_owned());
            Ok(())
        }
    }

    #[test]
    fn the_queue_round_trips_and_survives_a_reopen() {
        let held = Rc::new(Held::default());
        PrefsQueue::new(held.clone()).save(&[12, 7, 90]).expect("saved");
        let reopened = PrefsQueue::new(held.clone());
        assert_eq!(reopened.load(), vec![12, 7, 90]);
        assert_eq!(held.get(TCG_PLUS_QUEUE).as_deref(), Some("12,7,90"));
    }

    #[test]
    fn a_corrupt_value_reads_as_an_empty_queue() {
        let held = Rc::new(Held::default());
        held.set(TCG_PLUS_QUEUE, "12,oops,7").expect("set");
        assert!(PrefsQueue::new(held).load().is_empty());
    }

    #[test]
    fn an_empty_or_missing_value_is_an_empty_queue() {
        assert_eq!(parse_strict(""), Some(Vec::new()));
        assert_eq!(parse_strict("  "), Some(Vec::new()));
        assert_eq!(PrefsQueue::new(Rc::new(Held::default())).load(), Vec::<i64>::new());
    }

    #[test]
    fn the_numbers_may_have_spaces_around_them() {
        assert_eq!(parse_strict(" 3 , 4 "), Some(vec![3, 4]));
        assert_eq!(parse_strict("3,,4"), None);
    }
}
