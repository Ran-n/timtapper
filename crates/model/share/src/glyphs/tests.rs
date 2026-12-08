/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/08 16:42:30.894722
+ Revised: 	2026/12/08 16:42:30.894722
*/

//! Mixing one glyph pixel into the card: only inside it, by the coverage times the colour's own opacity.

use tiny_skia::{Color, Pixmap};

use super::blend;

fn black(w: u32, h: u32) -> Pixmap {
    let mut pixmap = Pixmap::new(w, h).expect("a pixmap");
    pixmap.fill(Color::BLACK);
    pixmap
}

fn red_at(pixmap: &Pixmap, index: usize) -> u8 {
    pixmap.pixels()[index].red()
}

#[test]
fn the_first_pixel_takes_ink() {
    let mut pixmap = black(4, 2);
    blend(&mut pixmap, (0.0, 0.0), Color::WHITE, 1.0);
    assert_eq!(red_at(&pixmap, 0), 255);
}

#[test]
fn points_off_the_card_change_nothing() {
    let mut pixmap = black(4, 2);
    let before = pixmap.clone();
    for at in [(-0.5, 0.0), (0.0, -0.5), (4.0, 0.0), (0.0, 2.0)] {
        blend(&mut pixmap, at, Color::WHITE, 1.0);
    }
    blend(&mut pixmap, (1.0, 1.0), Color::WHITE, 0.0);
    assert_eq!(
        pixmap.data(),
        before.data(),
        "past the right edge is not the next row's first pixel"
    );
}

#[test]
fn a_translucent_colour_mixes_by_its_opacity_times_the_coverage() {
    let mut pixmap = black(1, 1);
    let half_white = Color::from_rgba(1.0, 1.0, 1.0, 0.5).expect("a colour");
    blend(&mut pixmap, (0.0, 0.0), half_white, 0.5);
    assert_eq!(red_at(&pixmap, 0), 64, "a quarter of white over black");
}
