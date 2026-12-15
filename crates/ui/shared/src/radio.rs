/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 18:28:52.519242
+ Revised: 	2026/12/15 18:37:01.715728
*/

//! The keyboard of a radio group (WAI-ARIA): one Tab stop on the checked segment, and the arrow keys, Home and End move
//! the choice along the group and its focus with it. Shared by every radio group of the app (the event's round editors
//! and Settings' mode), so the rules are written once.

use std::sync::atomic::{AtomicU32, Ordering};

use dioxus::prelude::*;

/// Groups given so far on the screen: each radio group takes the next, so the ids of its segments never repeat.
static GROUPS: AtomicU32 = AtomicU32::new(0);

/// A group number no other radio group has been given.
#[must_use]
pub fn next_group() -> u32 {
    GROUPS.fetch_add(1, Ordering::Relaxed)
}

/// The segment a key moves a radio group's choice to, from segment `current` of `len`: Right and Down go forward,
/// Left and Up back (both wrapping), Home and End go to the first and the last. Other keys move nothing.
#[must_use]
pub fn key_target(key: &Key, current: usize, len: usize) -> Option<usize> {
    if len == 0 {
        return None;
    }
    match key {
        Key::ArrowRight | Key::ArrowDown => Some((current + 1) % len),
        Key::ArrowLeft | Key::ArrowUp => Some((current + len - 1) % len),
        Key::Home => Some(0),
        Key::End => Some(len - 1),
        _ => None,
    }
}

/// The element id of segment `index` of group `group`.
#[must_use]
pub fn segment_id(group: u32, index: usize) -> String {
    format!("segment-{group}-{index}")
}

/// Page script that moves the focus to segment `target` of group `group`, named by its id: not relative to whatever
/// has the focus, which a pick may already have moved into a sheet.
#[must_use]
pub fn focus_segment_script(group: u32, target: usize) -> String {
    format!("document.getElementById('{}')?.focus();", segment_id(group, target))
}

#[cfg(test)]
mod tests {
    use dioxus::prelude::*;

    use super::{focus_segment_script, key_target, next_group, segment_id};

    #[test]
    fn arrows_move_the_choice_forward_and_back_and_wrap_at_the_ends() {
        assert_eq!(key_target(&Key::ArrowRight, 0, 3), Some(1));
        assert_eq!(key_target(&Key::ArrowDown, 2, 3), Some(0));
        assert_eq!(key_target(&Key::ArrowLeft, 0, 3), Some(2));
        assert_eq!(key_target(&Key::ArrowUp, 1, 3), Some(0));
    }

    #[test]
    fn home_and_end_go_to_the_first_and_the_last_segment() {
        assert_eq!(key_target(&Key::Home, 2, 3), Some(0));
        assert_eq!(key_target(&Key::End, 0, 3), Some(2));
    }

    #[test]
    fn keys_that_do_not_move_the_choice_are_left_alone() {
        assert_eq!(key_target(&Key::Tab, 0, 3), None);
        assert_eq!(key_target(&Key::Enter, 0, 3), None);
        assert_eq!(key_target(&Key::ArrowRight, 0, 0), None);
    }

    #[test]
    fn a_focus_move_names_its_segment_by_id_not_by_what_has_the_focus() {
        let script = focus_segment_script(4, 2);
        assert_eq!(script, "document.getElementById('segment-4-2')?.focus();");
        assert!(!script.contains("activeElement"), "{script}");
        assert_eq!(segment_id(4, 2), "segment-4-2");
    }

    #[test]
    fn every_radio_group_gets_its_own_group_number() {
        assert_ne!(next_group(), next_group());
    }
}
