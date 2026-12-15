/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 11:14:50.982652
+ Revised: 	2026/12/15 11:25:19.881301
*/

//! A card is a control only when it can be pressed: a button to the keyboard and screen readers, pressed by Enter
//! or Space as by a click.

use dioxus::prelude::*;
use timtapper_ui_shared::{Card, activates, test_support::render};

#[test]
fn a_card_is_pressable_only_with_a_handler() {
    let still = render(|| rsx! { Card { "x" } });
    let pressable = render(|| rsx! { Card { onclick: |_| {}, "x" } });
    assert!(!still.contains("pressable"), "{still}");
    assert!(!still.contains("role="), "a still card is no control: {still}");
    assert!(!still.contains("tabindex"), "{still}");
    assert!(pressable.contains("card pressable"), "{pressable}");
    assert!(pressable.contains("role=\"button\""), "{pressable}");
    assert!(pressable.contains("tabindex=\"0\""), "{pressable}");
}

#[test]
fn enter_and_space_press_a_card_and_nothing_else_does() {
    assert!(activates(&Key::Enter));
    assert!(activates(&Key::Character(" ".into())));
    assert!(!activates(&Key::Character("a".into())));
    assert!(!activates(&Key::Tab));
}
