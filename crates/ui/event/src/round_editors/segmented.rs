/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 14:06:27.371211
+ Revised: 	2026/12/15 15:46:01.830520
*/

//! The segmented controls of a round's editors: a radio group (a kind, a best of), or a group of toggles (a best of
//! 1's game: who chose, the turn order, the result), where a tap on the picked segment clears it.

use std::sync::atomic::{AtomicU32, Ordering};

use dioxus::prelude::*;

/// One choice of a segmented control.
#[derive(Clone, PartialEq)]
pub(super) struct Segment {
    value: String,
    label: String,
}

/// How a segmented control's picks work: a choice is a radio group (a tap on the picked segment does nothing), a
/// toggle is a group of toggle buttons (a tap on the picked segment clears it).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Mode {
    Choice,
    Toggle,
}

/// The segments of one control, what is picked and how a tap picks.
#[derive(Clone, PartialEq)]
pub(super) struct Choice {
    segments: Vec<Segment>,
    picked: Option<String>,
    testid: String,
    mode: Mode,
}

impl Choice {
    /// A radio group: one segment is always the choice, and the picked one stays picked when tapped again.
    pub(super) fn radio(segments: Vec<Segment>, picked: Option<String>, testid: &str) -> Self {
        Self {
            segments,
            picked,
            testid: testid.to_owned(),
            mode: Mode::Choice,
        }
    }

    /// A group of toggles: each tap picks its segment, and a tap on the picked one clears it.
    pub(super) fn toggle(segments: Vec<Segment>, picked: Option<String>, testid: &str) -> Self {
        Self {
            mode: Mode::Toggle,
            ..Self::radio(segments, picked, testid)
        }
    }
}

/// Whether a segment is the picked one.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Held {
    Picked,
    Unpicked,
}

/// What a tap on a segment does.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Tap {
    /// Nothing: a radio's picked segment already is the choice.
    Nothing,
    /// Picks the segment with this value.
    Pick(String),
    /// Clears the choice: a toggle's picked segment.
    Clear,
}

/// What a tap on a segment of `mode` does, given whether that segment is held and its `value`.
pub(super) fn tap_on(mode: Mode, held: Held, value: &str) -> Tap {
    match (mode, held) {
        (Mode::Choice, Held::Picked) => Tap::Nothing,
        (Mode::Toggle, Held::Picked) => Tap::Clear,
        (_, Held::Unpicked) => Tap::Pick(value.to_owned()),
    }
}

/// Where a segment sits in its control: its index, how many there are, whether it is picked and holds the Tab stop,
/// how a tap on it picks, and the control's group (the segments' ids are named from it).
#[derive(Clone, Copy, PartialEq, Eq)]
struct Place {
    group: u32,
    index: usize,
    count: usize,
    picked: bool,
    stop: bool,
    mode: Mode,
}

/// Groups given so far on the screen: each segmented control takes the next, so the ids of their segments never repeat.
static GROUPS: AtomicU32 = AtomicU32::new(0);

/// A group number no other segmented control has been given.
fn next_group() -> u32 {
    GROUPS.fetch_add(1, Ordering::Relaxed)
}

/// The segments of `choice`, reporting each tap through `on_pick`. A radio group is one Tab stop (its picked segment,
/// else the first), and its arrow keys, Home and End move the choice and the focus along it, as a radio group does.
#[component]
pub(super) fn Segmented(choice: Choice, on_pick: EventHandler<Option<String>>) -> Element {
    let radio = choice.mode == Mode::Choice;
    let stop = tab_stop(&choice);
    let group = use_hook(next_group);
    let values: Vec<String> = choice.segments.iter().map(|s| s.value.clone()).collect();
    let on_key = EventHandler::new(move |(at, key): (usize, Key)| {
        if let Some(target) = key_target(&key, at, values.len()) {
            // the focus moves before the pick: a pick can open a sheet or a dialog, which takes the focus and gives it
            // back to this segment when it closes
            document::eval(&focus_segment_script(group, target));
            on_pick.call(Some(values[target].clone()));
        }
    });
    let count = choice.segments.len();
    rsx! {
        div { class: "segmented", role: if radio { "radiogroup" } else { "group" }, "data-testid": "{choice.testid}",
            for (index, segment) in choice.segments.iter().cloned().enumerate() {
                {
                    let place = Place {
                        group,
                        index,
                        count,
                        picked: choice.picked.as_ref() == Some(&segment.value),
                        stop: index == stop,
                        mode: choice.mode,
                    };
                    rsx! { SegmentButton { key: "{segment.value}", segment, place, on_pick, on_key } }
                }
            }
        }
    }
}

/// One segment: a radio (checked, with the Tab stop on the checked one) or a toggle button (pressed).
#[component]
fn SegmentButton(
    segment: Segment,
    place: Place,
    on_pick: EventHandler<Option<String>>,
    on_key: EventHandler<(usize, Key)>,
) -> Element {
    let radio = place.mode == Mode::Choice;
    let value = segment.value.clone();
    rsx! {
        button {
            id: segment_id(place.group, place.index),
            class: if place.picked { "segment selected" } else { "segment" },
            role: if radio { "radio" } else { "button" },
            "aria-checked": radio.then(|| place.picked.to_string()),
            "aria-pressed": (!radio).then(|| place.picked.to_string()),
            tabindex: radio.then_some(if place.stop { "0" } else { "-1" }),
            onkeydown: move |e| {
                let key = e.key();
                // a key that moves the choice is handled here (and not scrolled); Tab and the rest pass through
                if radio && key_target(&key, place.index, place.count).is_some() {
                    e.prevent_default();
                    on_key.call((place.index, key));
                }
            },
            onclick: move |_| {
                let held = if place.picked { Held::Picked } else { Held::Unpicked };
                match tap_on(place.mode, held, &value) {
                    Tap::Nothing => {}
                    Tap::Pick(picked) => on_pick.call(Some(picked)),
                    Tap::Clear => on_pick.call(None),
                }
            },
            "{segment.label}"
        }
    }
}

/// The index of the segment that holds the Tab stop of a radio group: the picked one, else the first.
fn tab_stop(choice: &Choice) -> usize {
    choice
        .picked
        .as_ref()
        .and_then(|picked| choice.segments.iter().position(|s| &s.value == picked))
        .unwrap_or(0)
}

/// The segment a key moves a radio group's choice to, from segment `current` of `len`: Right and Down go forward,
/// Left and Up back (both wrapping), Home and End go to the first and the last. Other keys move nothing.
#[must_use]
pub(super) fn key_target(key: &Key, current: usize, len: usize) -> Option<usize> {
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
fn segment_id(group: u32, index: usize) -> String {
    format!("segment-{group}-{index}")
}

/// Page script that moves the focus to segment `target` of group `group`, named by its id: not relative to whatever
/// has the focus, which a pick may already have moved into a sheet.
fn focus_segment_script(group: u32, target: usize) -> String {
    format!("document.getElementById('{}')?.focus();", segment_id(group, target))
}

/// Segments from `(value, label)` pairs.
pub(super) fn segments(pairs: &[(&str, String)]) -> Vec<Segment> {
    pairs
        .iter()
        .map(|(value, label)| Segment {
            value: (*value).to_owned(),
            label: label.clone(),
        })
        .collect()
}

/// The value a yes/no choice is picked as: `yes` or `no`, or nothing for an unknown one.
pub(super) fn tristate(value: Option<bool>, yes: &str, no: &str) -> Option<String> {
    value.map(|v| if v { yes } else { no }.to_owned())
}

#[cfg(test)]
mod tests {
    use dioxus::prelude::*;
    use timtapper_ui_shared::test_support::render;

    use super::{
        Choice, Held, Mode, Segmented, Tap, focus_segment_script, key_target, next_group, segments, tab_stop, tap_on,
    };

    #[test]
    fn a_radio_tapped_on_its_picked_segment_does_nothing() {
        assert_eq!(tap_on(Mode::Choice, Held::Picked, "swiss"), Tap::Nothing);
    }

    #[test]
    fn a_radio_tapped_on_another_segment_picks_it() {
        assert_eq!(
            tap_on(Mode::Choice, Held::Unpicked, "top_cut"),
            Tap::Pick("top_cut".to_owned())
        );
    }

    #[test]
    fn a_toggle_tapped_on_its_picked_segment_clears_it() {
        assert_eq!(tap_on(Mode::Toggle, Held::Picked, "won"), Tap::Clear);
    }

    #[test]
    fn a_toggle_tapped_on_another_segment_picks_it() {
        assert_eq!(
            tap_on(Mode::Toggle, Held::Unpicked, "lost"),
            Tap::Pick("lost".to_owned())
        );
    }

    #[component]
    fn Radio() -> Element {
        let choice = Choice::radio(
            segments(&[("1", "Best of 1".into()), ("3", "Best of 3".into())]),
            Some("1".into()),
            "best-of",
        );
        rsx! { Segmented { choice, on_pick: |_: Option<String>| {} } }
    }

    #[component]
    fn Toggles() -> Element {
        let choice = Choice::toggle(
            segments(&[("W", "Win".into()), ("L", "Loss".into())]),
            Some("W".into()),
            "result",
        );
        rsx! { Segmented { choice, on_pick: |_: Option<String>| {} } }
    }

    #[test]
    fn the_tab_stop_is_the_picked_segment_else_the_first() {
        let three = segments(&[("1", "a".into()), ("3", "b".into()), ("5", "c".into())]);
        let picked = |value: Option<&str>| Choice::radio(three.clone(), value.map(str::to_owned), "best-of");
        assert_eq!(tab_stop(&picked(Some("3"))), 1);
        assert_eq!(tab_stop(&picked(None)), 0);
        assert_eq!(tab_stop(&picked(Some("gone"))), 0);
    }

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
    fn a_radio_group_has_one_tab_stop_on_its_checked_segment() {
        let html = render(|| rsx! { Radio {} });
        assert!(html.contains("aria-checked=\"true\" tabindex=\"0\""), "{html}");
        assert_eq!(html.matches("tabindex=\"0\"").count(), 1, "{html}");
        assert_eq!(html.matches("tabindex=\"-1\"").count(), 1, "{html}");
    }

    #[test]
    fn toggles_are_not_in_a_roving_tab_order() {
        let html = render(|| rsx! { Toggles {} });
        assert!(!html.contains("tabindex"), "{html}");
    }

    #[test]
    fn a_choice_is_a_radio_group_with_its_checked_segment_marked() {
        let html = render(|| rsx! { Radio {} });
        assert!(html.contains("role=\"radiogroup\""), "{html}");
        assert!(html.contains("role=\"radio\""), "{html}");
        assert!(html.contains("aria-checked=\"true\""), "{html}");
    }

    #[test]
    fn toggles_are_buttons_with_their_pressed_state_marked() {
        let html = render(|| rsx! { Toggles {} });
        assert!(html.contains("role=\"group\""), "{html}");
        assert!(!html.contains("role=\"radio\""), "{html}");
        assert!(html.contains("aria-pressed=\"true\""), "{html}");
    }

    #[test]
    fn a_focus_move_names_its_segment_by_id_not_by_what_has_the_focus() {
        let script = focus_segment_script(4, 2);
        assert_eq!(script, "document.getElementById('segment-4-2')?.focus();");
        assert!(!script.contains("activeElement"), "{script}");
    }

    #[test]
    fn every_segmented_control_gets_its_own_group_number() {
        assert_ne!(next_group(), next_group());
    }

    #[test]
    fn each_segment_carries_the_id_its_focus_move_names() {
        let html = render(|| rsx! { Radio {} });
        assert_eq!(html.matches("id=\"segment-").count(), 2, "{html}");
    }
}
