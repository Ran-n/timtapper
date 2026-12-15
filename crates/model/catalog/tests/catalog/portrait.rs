/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:19.596421
+ Revised: 	2026/12/15 19:31:02.152417
*/

//! Portrait crops: size, placement, strips, refusals, and the same pixels as the Python app's crop.
//!
//! `tests/fixtures/card.png` is a synthetic 600×838 card; `python-crop-default.png` and `python-crop-two.png` are
//! the Python app's crop of it (its `_strip_box` and Pillow's LANCZOS, before WebP encoding) with the default face
//! and with two faces `(0.3, 0.3, 0.4)` and `(0.7, 0.35, 0.4)`, made on 2026-12-02 from the Python tree.

use image::{Rgb, RgbImage};
use proptest::prelude::*;
use timtapper_catalog::portrait::{
    DEFAULT_FACE, Face, PortraitError, SIZE, crop, crop_image, encode_webp, filename, strip_box,
};

const CARD: &[u8] = include_bytes!("../fixtures/card.png");

fn fixture(name: &str) -> RgbImage {
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    image::open(path).expect("fixture").to_rgb8()
}

/// The mean absolute difference per channel, and the largest one.
fn difference(a: &RgbImage, b: &RgbImage) -> (f64, u8) {
    assert_eq!(a.dimensions(), b.dimensions());
    let diffs: Vec<u8> = a.as_raw().iter().zip(b.as_raw()).map(|(x, y)| x.abs_diff(*y)).collect();
    let total: u64 = diffs.iter().map(|d| u64::from(*d)).sum();
    #[expect(
        clippy::cast_precision_loss,
        reason = "a test's average over at most a few hundred thousand values"
    )]
    let mean = total as f64 / diffs.len() as f64;
    (mean, diffs.iter().copied().max().unwrap_or(0))
}

/// Pillow's and the `image` crate's Lanczos filters differ in their last bits; a mean under 1 and no pixel off by
/// more than 24 out of 255 (at sharp edges) is the same crop to the eye.
#[test]
fn crops_match_the_python_apps() {
    let two = [
        Face {
            cx: 0.3,
            cy: 0.3,
            side: 0.4,
        },
        Face {
            cx: 0.7,
            cy: 0.35,
            side: 0.4,
        },
    ];
    for (faces, golden) in [
        (&[DEFAULT_FACE][..], "python-crop-default.png"),
        (&two[..], "python-crop-two.png"),
    ] {
        let ours = crop(CARD, faces, SIZE).expect("crops");
        let (mean, max) = difference(&ours, &fixture(golden));
        assert!(mean < 1.0 && max <= 24, "{golden}: mean {mean:.3}, max {max}");
    }
}

#[test]
fn any_card_size_gives_a_square_portrait_that_encodes() {
    for (w, h) in [(600, 838), (300, 419), (1200, 1676)] {
        let card = RgbImage::from_pixel(w, h, Rgb([200, 30, 30]));
        let portrait = crop_image(&card, &[DEFAULT_FACE], SIZE).expect("crops");
        assert_eq!(portrait.dimensions(), (SIZE, SIZE));
        let webp = encode_webp(&portrait).expect("encodes");
        assert_eq!(
            image::load_from_memory(&webp).expect("decodes").to_rgb8(),
            portrait,
            "lossless"
        );
    }
    let small = crop_image(&RgbImage::new(600, 838), &[DEFAULT_FACE], 56).expect("crops");
    assert_eq!(small.dimensions(), (56, 56));
}

#[test]
fn the_crop_centres_on_the_placed_face() {
    let mut card = RgbImage::from_pixel(600, 838, Rgb([128, 128, 128]));
    for (x, y, p) in card.enumerate_pixels_mut() {
        if (280..320).contains(&x) && (380..420).contains(&y) {
            *p = Rgb([255, 0, 0]);
        }
    }
    let face = Face {
        cx: 0.5,
        cy: 400.0 / 600.0,
        side: 0.2,
    };
    let portrait = crop_image(&card, &[face], SIZE).expect("crops");
    assert_eq!(portrait.get_pixel(SIZE / 2, SIZE / 2), &Rgb([255, 0, 0]));
    assert_eq!(portrait.get_pixel(2, 2), &Rgb([128, 128, 128]));
}

#[test]
fn boxes_stay_inside_the_card() {
    for face in [
        Face {
            cx: 0.0,
            cy: 0.0,
            side: 0.5,
        },
        Face {
            cx: 1.0,
            cy: 2.0,
            side: 0.5,
        },
        Face {
            cx: 0.5,
            cy: 0.5,
            side: 3.0,
        },
    ] {
        let b = strip_box((600, 838), face, 1);
        assert!(
            b.x + b.width <= 600 && b.y + b.height <= 838 && b.width > 0,
            "{face:?} -> {b:?}"
        );
    }
}

#[test]
fn two_faces_fill_one_half_each_and_three_split_the_width_evenly() {
    let mut card = RgbImage::from_pixel(600, 838, Rgb([0, 0, 255]));
    for (x, _, p) in card.enumerate_pixels_mut() {
        if x < 300 {
            *p = Rgb([255, 0, 0]);
        }
    }
    let faces = [
        Face {
            cx: 0.25,
            cy: 0.5,
            side: 0.3,
        },
        Face {
            cx: 0.75,
            cy: 0.5,
            side: 0.3,
        },
    ];
    let portrait = crop_image(&card, &faces, SIZE).expect("crops");
    assert_eq!(portrait.get_pixel(10, 80), &Rgb([255, 0, 0]));
    assert_eq!(portrait.get_pixel(SIZE - 10, 80), &Rgb([0, 0, 255]));
    let three = strip_box((600, 838), DEFAULT_FACE, 3);
    assert!((f64::from(three.width) - (f64::from(three.height) / 3.0).round_ties_even()).abs() < f64::EPSILON);
}

#[test]
fn a_crop_needs_a_face_and_an_image() {
    assert_eq!(crop(CARD, &[], SIZE), Err(PortraitError::NoFace));
    for junk in [&b""[..], b"not an image", b"<html>404</html>"] {
        assert!(matches!(
            crop(junk, &[DEFAULT_FACE], SIZE),
            Err(PortraitError::NotAnImage(_))
        ));
    }
}

#[test]
fn only_card_codes_name_a_portrait_file() {
    assert_eq!(filename("OP01-001").as_deref(), Ok("OP01-001.webp"));
    for code in ["../../evil", "..\\OP01-001", "OP01-001\n", "", "OP01-001/x"] {
        assert_eq!(
            filename(code),
            Err(PortraitError::NotACardCode(code.to_owned())),
            "{code:?}"
        );
    }
}

proptest! {
    #[test]
    fn any_faces_give_a_square_portrait(faces in prop::collection::vec((0.0..1.0f64, 0.0..1.5f64, 0.05..1.2f64), 1..4)) {
        let faces: Vec<Face> = faces.into_iter().map(|(cx, cy, side)| Face { cx, cy, side }).collect();
        let portrait = crop_image(&RgbImage::new(120, 168), &faces, 48).expect("crops");
        prop_assert_eq!(portrait.dimensions(), (48, 48));
    }

    #[test]
    fn strip_boxes_stay_inside_the_card(
        ((cx, cy, side), strips, (w, h)) in (
            (-0.5..1.5f64, -0.5..2.0f64, 0.01..2.0f64),
            1u32..4,
            (10u32..900, 10u32..1200),
        )
    ) {
        let b = strip_box((w, h), Face { cx, cy, side }, strips);
        prop_assert!(b.x + b.width <= w && b.y + b.height <= h);
    }
}
