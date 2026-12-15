/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 14:06:27.371211
+ Revised: 	2026/12/15 14:06:32.973190
*/

//! The segmented controls of a round's editors: a radio group (a kind, a best of), or a group of toggles (a best of
//! 1's game: who chose, the turn order, the result), where a tap on the picked segment clears it.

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

/// The segments of `choice`, reporting each tap through `on_pick`.
#[component]
pub(super) fn Segmented(choice: Choice, on_pick: EventHandler<Option<String>>) -> Element {
    let radio = choice.mode == Mode::Choice;
    rsx! {
        div { class: "segmented", role: if radio { "radiogroup" } else { "group" }, "data-testid": "{choice.testid}",
            for segment in choice.segments.clone() {
                {
                    let selected = choice.picked.as_ref() == Some(&segment.value);
                    let value = segment.value.clone();
                    let mode = choice.mode;
                    rsx! {
                        button {
                            key: "{segment.value}",
                            class: if selected { "segment selected" } else { "segment" },
                            role: if radio { "radio" } else { "button" },
                            "aria-checked": radio.then(|| selected.to_string()),
                            "aria-pressed": (!radio).then(|| selected.to_string()),
                            onclick: move |_| {
                                let held = if selected { Held::Picked } else { Held::Unpicked };
                                match tap_on(mode, held, &value) {
                                    Tap::Nothing => {}
                                    Tap::Pick(picked) => on_pick.call(Some(picked)),
                                    Tap::Clear => on_pick.call(None),
                                }
                            },
                            "{segment.label}"
                        }
                    }
                }
            }
        }
    }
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

    use super::{Choice, Held, Mode, Segmented, Tap, segments, tap_on};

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
}
