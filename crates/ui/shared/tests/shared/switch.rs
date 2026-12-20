/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/20 02:58:42.358997
+ Revised: 	2026/12/20 02:58:42.358997
*/

//! The switch: its off boundary reaches 3:1 on every surface it sits on, and its on track reads apart from its off one, on
//! every palette in both modes.

use timtapper_ui_shared::{MIN_BOUNDARY_CONTRAST, contrast, get_theme};

use super::theme::{every_scheme, is_hex};

#[test]
fn every_switch_boundary_reaches_3_to_1_on_every_surface_it_sits_on() {
    for (key, brightness) in every_scheme() {
        let s = get_theme(Some(key)).scheme(brightness);
        let boundary = s.boundary();
        assert!(is_hex(&boundary), "{key} {brightness:?}: {boundary}");
        for surface in s.surfaces() {
            let ratio = contrast(&boundary, &surface);
            assert!(
                ratio >= MIN_BOUNDARY_CONTRAST,
                "{key} {brightness:?}: switch boundary {boundary} on {surface} is {ratio:.2}"
            );
        }
        assert!(
            s.css_vars().contains(&format!("--switch-off: {boundary};")),
            "{key} {brightness:?}: the page reads the boundary as --switch-off"
        );
    }
}

#[test]
fn a_switch_on_its_track_reads_apart_from_off_on_every_scheme() {
    // the on track is the accent, the off track the surface it sits on: the state change itself is a 3:1 difference
    for (key, brightness) in every_scheme() {
        let s = get_theme(Some(key)).scheme(brightness);
        let ratio = contrast(&s.inks().primary, s.surface_highest);
        assert!(
            ratio >= MIN_BOUNDARY_CONTRAST,
            "{key} {brightness:?}: the on track against the off one is {ratio:.2}"
        );
    }
}

#[test]
fn a_switch_boundary_that_already_reads_is_the_outline_itself() {
    // a palette whose outline reads on every surface keeps it: the switch looks as the theme draws its borders
    for (key, brightness) in every_scheme() {
        let s = get_theme(Some(key)).scheme(brightness);
        let reads = s
            .surfaces()
            .iter()
            .all(|b| contrast(s.outline, b) >= MIN_BOUNDARY_CONTRAST);
        if reads {
            assert_eq!(s.boundary(), s.outline, "{key} {brightness:?}");
        }
    }
}
