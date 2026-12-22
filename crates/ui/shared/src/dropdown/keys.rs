/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:37:28.897377
+ Revised: 	2026/12/23 00:17:59.948386
*/

//! What a key asks of an open or closed dropdown, and where the highlight moves. Pure, so the keyboard rules are tested
//! without a screen.

use dioxus::prelude::Key;

/// What a key does to a dropdown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyAction {
    /// Open the list, its highlight on the chosen option.
    Open,
    /// Close the list without a change (Escape, Tab).
    Close,
    /// Pick the highlighted option and close (Enter, Space while open).
    Pick,
    /// Move the highlight.
    Move(Step),
    /// Jump to the next option whose label starts with this character, and pick it when the list is closed.
    Type(char),
    /// Nothing (any other key).
    Ignore,
}

/// Where the highlight goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// One option down.
    Down,
    /// One option up.
    Up,
    /// The first option.
    First,
    /// The last option.
    Last,
}

/// Whether the list is open and whether Alt is held, as a key is pressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyState {
    /// Alt is held.
    pub alt: bool,
    /// The list is open.
    pub open: bool,
}

/// What `key` does, in `state`.
#[must_use]
pub fn action_for(key: &Key, state: KeyState) -> KeyAction {
    let open = state.open;
    match key {
        Key::ArrowDown if state.alt => KeyAction::Open,
        Key::ArrowDown => KeyAction::Move(Step::Down),
        Key::ArrowUp => KeyAction::Move(Step::Up),
        Key::Home => KeyAction::Move(Step::First),
        Key::End => KeyAction::Move(Step::Last),
        Key::Enter if open => KeyAction::Pick,
        Key::Enter => KeyAction::Open,
        Key::Escape | Key::Tab if open => KeyAction::Close,
        Key::Character(text) if text == " " && open => KeyAction::Pick,
        Key::Character(text) if text == " " => KeyAction::Open,
        Key::Character(text) => text.chars().next().map_or(KeyAction::Ignore, KeyAction::Type),
        _ => KeyAction::Ignore,
    }
}

/// The highlight after `step`, in a list of `len` options, from `current` (clamped; an empty list stays at 0).
#[must_use]
pub fn moved(current: usize, len: usize, step: Step) -> usize {
    let last = len.saturating_sub(1);
    match step {
        Step::Down => (current + 1).min(last),
        Step::Up => current.saturating_sub(1),
        Step::First => 0,
        Step::Last => last,
    }
}

/// The next option after `from` (wrapping) whose label starts with `typed`, ignoring case; `None` if none does.
#[must_use]
pub fn type_ahead(labels: &[&str], from: usize, typed: char) -> Option<usize> {
    let wanted = typed.to_lowercase().next()?;
    let len = labels.len();
    (1..=len).map(|step| (from + step) % len).find(|&at| {
        labels[at]
            .chars()
            .next()
            .is_some_and(|c| c.to_lowercase().next() == Some(wanted))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrows_and_home_end_move_within_the_list() {
        assert_eq!(moved(0, 3, Step::Down), 1);
        assert_eq!(moved(2, 3, Step::Down), 2, "the last stays put");
        assert_eq!(moved(0, 3, Step::Up), 0, "the first stays put");
        assert_eq!(moved(1, 3, Step::Last), 2);
        assert_eq!(moved(2, 3, Step::First), 0);
        assert_eq!(moved(0, 0, Step::Last), 0, "an empty list has no move");
    }

    #[test]
    fn typing_jumps_to_the_next_label_that_starts_with_the_letter_and_wraps() {
        let labels = ["All sets", "OP01", "OP05", "ST01"];
        assert_eq!(type_ahead(&labels, 0, 'o'), Some(1));
        assert_eq!(
            type_ahead(&labels, 1, 'O'),
            Some(2),
            "from the current one, ignoring case"
        );
        assert_eq!(type_ahead(&labels, 2, 'a'), Some(0), "wraps round to the top");
        assert_eq!(type_ahead(&labels, 0, 'z'), None);
    }

    #[test]
    fn the_arrows_and_enter_do_what_a_list_does() {
        let closed = KeyState {
            alt: false,
            open: false,
        };
        let open = KeyState { alt: false, open: true };
        assert_eq!(
            action_for(&Key::ArrowDown, KeyState { alt: true, ..closed }),
            KeyAction::Open
        );
        assert_eq!(action_for(&Key::ArrowDown, closed), KeyAction::Move(Step::Down));
        assert_eq!(action_for(&Key::Enter, open), KeyAction::Pick);
        assert_eq!(action_for(&Key::Enter, closed), KeyAction::Open);
        assert_eq!(action_for(&Key::Home, open), KeyAction::Move(Step::First));
    }

    #[test]
    fn escape_tab_space_and_letters_map_to_their_actions() {
        let text = |s: &str| Key::Character(s.to_owned());
        let closed = KeyState {
            alt: false,
            open: false,
        };
        let open = KeyState { alt: false, open: true };
        assert_eq!(action_for(&text(" "), open), KeyAction::Pick);
        assert_eq!(action_for(&text(" "), closed), KeyAction::Open);
        assert_eq!(action_for(&Key::Escape, open), KeyAction::Close);
        assert_eq!(action_for(&Key::Tab, open), KeyAction::Close);
        assert_eq!(action_for(&Key::Escape, closed), KeyAction::Ignore);
        assert_eq!(action_for(&text("o"), closed), KeyAction::Type('o'));
        assert_eq!(action_for(&Key::Shift, open), KeyAction::Ignore);
    }
}
