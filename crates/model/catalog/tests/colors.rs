/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:02:26.165400
+ Revised: 	2026/12/05 21:44:36.996427
*/

//! Card colours (`tests/core/test_card_colors.py`).

use timtapper_catalog::{CARD_COLORS, UNKNOWN_COLOR, leader_hues, rgb};

fn hue(name: &str) -> &'static str {
    CARD_COLORS.iter().find(|(n, _)| *n == name).expect("a card colour").1
}

#[test]
fn rgb_reads_hex_with_or_without_the_hash() {
    assert_eq!(rgb("#d63031"), Some([214, 48, 49]));
    assert_eq!(rgb("5a6270"), Some([90, 98, 112]));
}

#[test]
fn rgb_refuses_what_isnt_six_hex_digits() {
    for bad in ["", "#fff", "#gg0000", "#d630311", "#d6303ñ"] {
        assert_eq!(rgb(bad), None, "{bad}");
    }
}

#[test]
fn every_hue_is_valid() {
    assert!(CARD_COLORS.iter().all(|(_, h)| rgb(h).is_some()));
    assert!(rgb(UNKNOWN_COLOR).is_some());
}

#[test]
fn leader_hues_keep_order_and_fall_back_for_unknown_or_missing_colours() {
    assert_eq!(leader_hues(&["Purple", "Black"]), [hue("Purple"), hue("Black")]);
    assert_eq!(leader_hues(&["Pink"]), [UNKNOWN_COLOR]);
    assert_eq!(leader_hues(&[]), [UNKNOWN_COLOR]);
}
