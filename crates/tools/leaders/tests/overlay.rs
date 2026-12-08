/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/08 16:25:30.525346
+ Revised: 	2026/12/08 16:25:30.525346
*/

//! Lifting a watermark off a card: a translucent one gives back the art, a solid word is painted from the art
//! around it, impossible overlays are refused, and two exact goldens pin every pixel the mask, the blur and the lift
//! touch.

use std::path::Path;

use image::{GrayImage, Luma, Rgb, RgbImage};
use timtapper_leaders::overlay::{Overlay, WATERMARK_ALPHA, Word, lift};

fn blended(colour: [u8; 3]) -> Rgb<u8> {
    let blend = |c: u8| {
        let v = (255.0 * WATERMARK_ALPHA + f64::from(c) * (1.0 - WATERMARK_ALPHA)).round();
        (0..=255u8).find(|b| f64::from(*b) >= v).unwrap_or(255)
    };
    Rgb(colour.map(blend))
}

#[test]
fn a_lifted_watermark_gives_back_the_art_and_leaves_the_rest() {
    let art = [12u8, 200, 90];
    let mut card = RgbImage::from_pixel(200, 280, Rgb(art));
    for (x, y, p) in card.enumerate_pixels_mut() {
        if (40..160).contains(&x) && (100..140).contains(&y) {
            *p = blended(art);
        }
    }
    let overlay = Overlay {
        boxes: vec![[0.2, 0.5, 0.8, 0.7]],
        word: None,
        alpha: WATERMARK_ALPHA,
    };
    let lifted = lift(&card, &overlay, None).expect("lifts");
    let centre = lifted.get_pixel(100, 120).0;
    assert!(centre.iter().zip(art).all(|(a, b)| a.abs_diff(b) <= 2), "{centre:?}");
    assert_eq!(lifted.get_pixel(5, 5).0, art, "far from the box: untouched");
}

#[test]
fn a_solid_word_is_painted_from_the_art_around_it() {
    let mut card = RgbImage::from_pixel(200, 280, Rgb([30, 60, 90]));
    let glyphs = GrayImage::from_fn(50, 10, |x, _| Luma([if x % 10 < 6 { 255 } else { 0 }]));
    for (x, y, p) in card.enumerate_pixels_mut() {
        if (20..120).contains(&x) && (100..120).contains(&y) && (x - 20) % 20 < 12 {
            *p = Rgb([255, 255, 255]);
        }
    }
    let overlay = Overlay {
        boxes: Vec::new(),
        word: Some(Word {
            x: 0.1,
            y: 0.5,
            width: 0.5,
        }),
        alpha: 1.0,
    };
    let filled = lift(&card, &overlay, Some(&glyphs)).expect("fills");
    let p = filled.get_pixel(25, 105).0;
    assert!(p.iter().zip([30u8, 60, 90]).all(|(a, b)| a.abs_diff(b) <= 8), "{p:?}");
}

/// A card whose every pixel differs from its neighbours, so a box edge, a letter or the blur one pixel off shows. It
/// carries no real watermark, so the lifted areas come out dark: the golden pins pixels, not a believable card.
fn gradient_card() -> RgbImage {
    RgbImage::from_fn(200, 280, |x, y| {
        let (x, y) = (
            u8::try_from(x % 256).expect("byte"),
            u8::try_from(y % 256).expect("byte"),
        );
        Rgb([x, y, x.wrapping_mul(3) ^ y])
    })
}

/// Compares `image` with `tests/golden/<name>.png` exactly; `TIMTAPPER_UPDATE_BASELINES=1` rewrites it instead
/// (look at it before committing it).
fn matches_golden(name: &str, image: &RgbImage) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("golden")
        .join(format!("{name}.png"));
    if std::env::var("TIMTAPPER_UPDATE_BASELINES").as_deref() == Ok("1") {
        std::fs::create_dir_all(path.parent().expect("folder")).expect("folder made");
        image.save(&path).expect("golden written");
        return;
    }
    let golden = image::open(&path)
        .unwrap_or_else(|e| panic!("{name}.png: {e}"))
        .to_rgb8();
    let changed = golden.pixels().zip(image.pixels()).filter(|(a, b)| a != b).count();
    assert_eq!((golden.dimensions(), changed), (image.dimensions(), 0), "{name}");
}

fn glyphs() -> GrayImage {
    GrayImage::from_fn(50, 10, |x, y| Luma([if x % 10 < 6 && y % 5 != 4 { 255 } else { 0 }]))
}

#[test]
fn a_lifted_box_and_word_match_their_golden_pixel_for_pixel() {
    let overlay = Overlay {
        boxes: vec![[0.2, 0.5, 0.8, 0.7], [0.105, 0.1, 0.255, 0.2]],
        word: Some(Word {
            x: 0.3,
            y: 0.9,
            width: 0.45,
        }),
        alpha: WATERMARK_ALPHA,
    };
    let lifted = lift(&gradient_card(), &overlay, Some(&glyphs())).expect("lifts");
    matches_golden("overlay-lifted", &lifted);
}

#[test]
fn a_solid_word_filled_from_around_matches_its_golden_pixel_for_pixel() {
    let overlay = Overlay {
        boxes: Vec::new(),
        word: Some(Word {
            x: 0.1,
            y: 0.5,
            width: 0.5,
        }),
        alpha: 1.0,
    };
    let filled = lift(&gradient_card(), &overlay, Some(&glyphs())).expect("fills");
    matches_golden("overlay-solid", &filled);
}

#[test]
fn impossible_overlays_are_refused() {
    let card = RgbImage::new(10, 10);
    let word = Overlay {
        boxes: Vec::new(),
        word: Some(Word {
            x: 0.0,
            y: 0.0,
            width: 0.5,
        }),
        alpha: WATERMARK_ALPHA,
    };
    assert!(lift(&card, &word, None).is_err(), "a word needs its glyphs");
    for alpha in [0.0, -0.1, 1.01] {
        assert!(
            lift(
                &card,
                &Overlay {
                    boxes: Vec::new(),
                    word: None,
                    alpha
                },
                None
            )
            .is_err(),
            "{alpha}"
        );
    }
}
