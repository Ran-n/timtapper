/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/08 16:44:36.065916
+ Revised: 	2026/12/10 11:52:45.384886
*/

//! Sizing text: the largest step that fits, shrinking past the smallest step for text that still doesn't (down to
//! the floor), and wrapping that breaks a word only when it is wider than the room.

use super::{FLOOR, Sizes, Weight, fit, pieces, width, wrap};

const SIZES: Sizes = Sizes {
    largest: 40.0,
    smallest: 24.0,
};

#[test]
fn text_that_fits_takes_the_largest_size_that_does() {
    assert!((fit("3-1", Weight::ExtraBold, SIZES, 500.0) - 40.0).abs() < f32::EPSILON);
    let size = fit("Regional Championship", Weight::ExtraBold, SIZES, 450.0);
    assert!((24.0..40.0).contains(&size), "{size}");
    assert!(width("Regional Championship", Weight::ExtraBold, size) <= 450.0);
}

#[test]
fn text_too_wide_at_the_smallest_step_shrinks_below_it_until_it_fits() {
    let text = "100000-100000";
    let size = fit(text, Weight::ExtraBold, SIZES, 150.0);
    assert!(size < SIZES.smallest && size > FLOOR, "{size}");
    assert!(width(text, Weight::ExtraBold, size) <= 150.0);
    assert!(
        width(text, Weight::ExtraBold, size + 2.0) > 150.0,
        "the largest such size, in steps of 2"
    );
}

#[test]
fn text_too_wide_even_at_the_floor_stops_there() {
    let size = fit(&"W".repeat(300), Weight::ExtraBold, SIZES, 100.0);
    assert!((size - FLOOR).abs() < f32::EPSILON, "{size}");
}

#[test]
fn a_word_wider_than_the_room_is_broken_between_letters_and_others_are_kept_whole() {
    let (size, lines) = wrap(&format!("Go {}", "W".repeat(60)), Weight::ExtraBold, SIZES, (400.0, 2));
    assert!((size - SIZES.smallest).abs() < f32::EPSILON);
    assert!(lines.len() > 2, "{lines:?}");
    assert!(
        lines.iter().all(|l| width(l, Weight::ExtraBold, size) <= 400.0),
        "{lines:?}"
    );
    assert_eq!(lines.concat().replace(' ', ""), format!("Go{}", "W".repeat(60)));
    let (_, whole) = wrap("Thursday locals at the shop", Weight::ExtraBold, SIZES, (400.0, 2));
    assert!(
        whole
            .iter()
            .all(|l| !l.is_empty() && l.split(' ').all(|w| "Thursday locals at the shop".contains(w)))
    );
}

#[test]
fn text_exactly_as_wide_as_the_room_fits_and_is_not_shrunk_or_cut() {
    let text = "100000-100000";
    let room = width(text, Weight::ExtraBold, 20.0);
    assert!(
        (fit(text, Weight::ExtraBold, SIZES, room) - 20.0).abs() < f32::EPSILON,
        "shrunk past the size it fits at"
    );
    let two = width("WW", Weight::ExtraBold, 24.0);
    assert_eq!(pieces("WWWW", Weight::ExtraBold, 24.0, two), ["WW", "WW"]);
}
