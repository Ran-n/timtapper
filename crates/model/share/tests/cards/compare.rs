/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 22:26:21.821189
+ Revised: 	2026/12/08 16:15:20.670926
*/

//! Comparing a rendered card with a checked-in image: Rust's own goldens exactly, and the Python goldens at layout
//! level, downscaled, since two rasterisers never agree pixel for pixel.

use std::path::PathBuf;

use image::{RgbImage, imageops::FilterType};

/// Rust's own goldens must match exactly: the cards are drawn in pure Rust, pixel for pixel the same on every run on
/// Windows `x86_64`, where these tests run (here and in CI); a tolerance let 1-pixel layout mistakes through (a mutation
/// run, 2026-12-08). Another host's rounding may differ: rewrite the goldens there only to compare, never to commit.
const PIXEL_TOLERANCE: u8 = 0;
/// Of 1080 × 1350.
const MAX_CHANGED: usize = 0;
/// The layout comparison's scale: each compared pixel averages a 10 × 10 block.
const LAYOUT_SCALE: u32 = 10;

fn dir(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join(name)
}

/// A PNG's pixels.
pub fn decode(png: &[u8]) -> RgbImage {
    image::load_from_memory(png).expect("a PNG").to_rgb8()
}

/// Pixels whose largest channel difference passes `tolerance`.
pub fn changed(a: &RgbImage, b: &RgbImage, tolerance: u8) -> usize {
    assert_eq!(a.dimensions(), b.dimensions());
    a.pixels()
        .zip(b.pixels())
        .filter(|(p, q)| p.0.iter().zip(q.0).any(|(x, y)| x.abs_diff(y) > tolerance))
        .count()
}

/// Compares `png` with `tests/golden/<name>.png`; with `TIMTAPPER_UPDATE_BASELINES=1` rewrites it instead (look at
/// every rewritten image before committing it). A failure leaves the actual card in the target folder.
pub fn golden(name: &str, png: &[u8]) {
    let path = dir("golden").join(format!("{name}.png"));
    if std::env::var("TIMTAPPER_UPDATE_BASELINES").as_deref() == Ok("1") {
        std::fs::write(&path, png).expect("golden written");
        return;
    }
    let expected = image::open(&path)
        .unwrap_or_else(|e| panic!("no golden {name}.png ({e}); create it with TIMTAPPER_UPDATE_BASELINES=1"))
        .to_rgb8();
    let actual = decode(png);
    let n = changed(&actual, &expected, PIXEL_TOLERANCE);
    if n > MAX_CHANGED {
        let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}-actual.png"));
        actual.save(&out).expect("actual saved");
        panic!("{name}: {n} pixels changed; see {}", out.display());
    }
}

/// The share of downscaled pixels that differ by more than `tolerance` between `png` and the Python golden
/// `tests/fixtures/python/<name>.png`.
pub fn layout_difference(name: &str, png: &[u8], tolerance: u8) -> f64 {
    let python = image::open(dir("fixtures").join("python").join(format!("{name}.png"))).expect("python golden");
    let small = |img: &image::DynamicImage| {
        let (w, h) = (img.width() / LAYOUT_SCALE, img.height() / LAYOUT_SCALE);
        img.resize_exact(w, h, FilterType::Triangle).to_rgb8()
    };
    let (a, b) = (small(&image::load_from_memory(png).expect("png")), small(&python));
    let total = a.pixels().len();
    #[expect(clippy::cast_precision_loss, reason = "a few thousand pixels")]
    let share = changed(&a, &b, tolerance) as f64 / total as f64;
    share
}
