/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 11:25:28.596077
+ Revised: 	2026/12/22 19:22:10.492084
*/

//! The sheet's filters as they are remembered: the search, the colour chips and the set. Each is read when the sheet
//! opens. The colours and the set are written as the person sets them; the search is written when the sheet closes,
//! its latest text waiting until then, so a key never writes the store. A pick empties the search (it has done its
//! job), so the next opening shows the whole list under the remembered colours and set.

use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;
use timtapper_catalog::{CARD_COLORS, LeaderFilter};
use timtapper_prefs::{PICKER_COLORS, PICKER_QUERY, PICKER_SET};

use crate::{SettingsStore, remember_setting};

/// The sheet's filters: their signals, and the callbacks that change each one and remember it.
#[derive(Clone, Copy)]
pub struct PickerFilters {
    /// The search text.
    pub query: Signal<String>,
    /// The chosen colour names.
    pub colors: Signal<Vec<String>>,
    /// The set code, empty for all sets.
    pub set_code: Signal<String>,
    /// Runs with the search text as it is typed.
    pub on_input: Callback<String>,
    /// Runs with a colour name, to choose it or drop it.
    pub on_toggle: Callback<String>,
    /// Runs with the set code chosen.
    pub on_set: Callback<String>,
    /// Runs when a leader is picked: the search is emptied, so the next picker starts with the whole list.
    pub on_picked: Callback<()>,
}

impl PickerFilters {
    /// The catalogue filter these three values make.
    #[must_use]
    pub fn leader_filter(&self) -> LeaderFilter {
        LeaderFilter {
            query: (self.query)(),
            colors: (self.colors)(),
            set_code: Some((self.set_code)()).filter(|s| !s.is_empty()),
        }
    }
}

/// The sheet's filters, as remembered; `codes` are the sets the catalogue offers now.
pub fn use_picker_filters(settings: Rc<dyn SettingsStore>, codes: &[String]) -> PickerFilters {
    let mut query = use_signal(|| settings.get(PICKER_QUERY).unwrap_or_default());
    let opened = query.peek().clone();
    let typed = use_hook({
        let opened = opened.clone();
        move || Rc::new(RefCell::new(opened))
    });
    let colors = use_signal(|| kept_colors(&settings.get(PICKER_COLORS).unwrap_or_default()));
    let mut set_code = use_signal(|| kept_set(&*settings, codes));
    remember_on_close(settings.clone(), typed.clone(), opened);
    let on_input = use_callback({
        let typed = typed.clone();
        move |text: String| {
            typed.borrow_mut().clone_from(&text);
            query.set(text);
        }
    });
    let on_toggle = use_color_toggle(settings.clone(), colors);
    let on_set = use_callback(move |code: String| {
        remember_setting(&*settings, PICKER_SET, &code);
        set_code.set(code);
    });
    let on_picked = use_callback(move |(): ()| {
        typed.borrow_mut().clear();
        query.set(String::new());
    });
    PickerFilters {
        query,
        colors,
        set_code,
        on_input,
        on_toggle,
        on_set,
        on_picked,
    }
}

/// The colour toggle: flips the colour in the picked ones and remembers them.
fn use_color_toggle(settings: Rc<dyn SettingsStore>, mut colors: Signal<Vec<String>>) -> Callback<String> {
    use_callback(move |color: String| {
        let joined = {
            let mut picked = colors.write();
            toggle(&mut picked, &color);
            picked.join(",")
        };
        remember_setting(&*settings, PICKER_COLORS, &joined);
    })
}

/// Writes the search when the sheet closes, if it changed. Its latest text waits in `typed`, off the signal, because a
/// signal may already be gone when the sheet's hooks drop.
fn remember_on_close(settings: Rc<dyn SettingsStore>, typed: Rc<RefCell<String>>, opened: String) {
    use_drop(move || {
        let typed = typed.borrow();
        if let Some(text) = query_to_save(&opened, &typed) {
            remember_setting(&*settings, PICKER_QUERY, text);
        }
    });
}

/// The search to write when the sheet closes: the text typed, if it isn't the text the sheet opened with.
#[must_use]
fn query_to_save<'a>(opened: &str, typed: &'a str) -> Option<&'a str> {
    (typed != opened).then_some(typed)
}

/// The colours remembered, without any name that isn't a card colour.
fn kept_colors(joined: &str) -> Vec<String> {
    joined
        .split(',')
        .filter(|c| CARD_COLORS.iter().any(|(name, _)| name == c))
        .map(str::to_owned)
        .collect()
}

/// The set remembered, if the catalogue still offers it, or offers none (then there is nothing to check it against).
/// A set no longer offered would filter every leader out with nothing to say why, so it is forgotten and "All sets"
/// is shown.
fn kept_set(settings: &dyn SettingsStore, offered: &[String]) -> String {
    let stored = settings.get(PICKER_SET).unwrap_or_default();
    if stored.is_empty() || offered.is_empty() || offered.contains(&stored) {
        return stored;
    }
    remember_setting(settings, PICKER_SET, "");
    String::new()
}

/// Chooses `color` if it isn't chosen, drops it if it is.
fn toggle(picked: &mut Vec<String>, color: &str) {
    if let Some(at) = picked.iter().position(|c| c == color) {
        picked.remove(at);
    } else {
        picked.push(color.to_owned());
    }
}

#[cfg(test)]
mod tests {
    use super::query_to_save;

    #[test]
    fn a_search_is_written_only_when_it_changed_while_open() {
        assert_eq!(query_to_save("treasure", "treasure"), None);
        assert_eq!(query_to_save("", "treasure"), Some("treasure"));
        assert_eq!(query_to_save("treasure", ""), Some(""));
    }

    #[test]
    fn a_pick_empties_the_search_and_the_close_writes_the_empty_text() {
        assert_eq!(query_to_save("treasure", ""), Some(""));
    }

    #[test]
    fn a_pick_from_a_sheet_that_opened_empty_writes_nothing() {
        assert_eq!(query_to_save("", ""), None);
    }
}
