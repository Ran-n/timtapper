/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:23.665597
+ Revised: 	2026/12/05 22:26:55.265705
*/

//! Lifting the "SAMPLE" watermark off a card before cropping, as the Python builder did (`catalog/portraits.py`'s
//! `lift_overlay`): the white overlay was blended at a known opacity, so `original = (shown - 255 a) / (1 - a)`
//! inside its letters; the letters' faint outline is median-filtered away. A solid overlay left nothing to recover,
//! so it is painted from the art around it instead.

use image::{GrayImage, Luma, Rgb, RgbImage, imageops::FilterType};
use imageproc::{distance_transform::Norm, filter::median_filter, morphology};

/// Opacity of the white watermark, measured on flat art under it (OP09-001, ST22-001).
pub const WATERMARK_ALPHA: f64 = 0.717;
/// Blur sigmas for filling a solid watermark from the art around it, coarse to fine, and the passes at each.
const FILL_RADII: [f32; 6] = [32.0, 16.0, 8.0, 4.0, 2.0, 1.0];
const FILL_PASSES: usize = 6;
/// Half the width of the band along the letters' edges that's median-filtered after a lift (7 px wide).
const SEAM_RADIUS: u8 = 3;

/// Where the whole word sits: its top-left corner and width, fractions of the card's width.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Word {
    /// Left edge.
    pub x: f64,
    /// Top edge.
    pub y: f64,
    /// Width.
    pub width: f64,
}

/// A white overlay to undo: letter boxes `[x0, y0, x1, y1]` and/or the whole word drawn with the glyph mask, and
/// its opacity (1 for a solid one).
#[derive(Debug, Clone, PartialEq)]
pub struct Overlay {
    /// Letter boxes, fractions of the card's width.
    pub boxes: Vec<[f64; 4]>,
    /// The whole word.
    pub word: Option<Word>,
    /// The opacity, in (0, 1].
    pub alpha: f64,
}

/// Undoes `overlay` on `card`; `glyphs` is the word's mask (white letters on black), needed when it has a word.
///
/// # Errors
/// An overlay with a word but no glyph mask, or an opacity outside (0, 1].
pub fn lift(card: &RgbImage, overlay: &Overlay, glyphs: Option<&GrayImage>) -> Result<RgbImage, String> {
    if !(overlay.alpha > 0.0 && overlay.alpha <= 1.0) {
        return Err(format!("watermark opacity must be in (0, 1], not {}", overlay.alpha));
    }
    let mask = mask(card.dimensions(), overlay, glyphs)?;
    if overlay.alpha >= 1.0 {
        return Ok(fill(card, &mask));
    }
    let lifted = unblend(card, overlay.alpha);
    let out = composite(&lifted, card, &box_blur_half(&mask));
    let seam = edge_band(&mask);
    let smoothed = median_filter(&out, u32::from(SEAM_RADIUS), u32::from(SEAM_RADIUS));
    Ok(composite(&smoothed, &out, &seam))
}

fn px(fraction: f64, width: u32) -> i64 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a pixel position on a card a few thousand pixels wide"
    )]
    let rounded = (fraction * f64::from(width)).round_ties_even() as i64;
    rounded
}

/// The overlay's pixels: 255 inside a box or a letter.
fn mask((w, h): (u32, u32), overlay: &Overlay, glyphs: Option<&GrayImage>) -> Result<GrayImage, String> {
    let mut mask = GrayImage::new(w, h);
    for [x0, y0, x1, y1] in &overlay.boxes {
        let (left, top, right, bottom) = (px(*x0, w), px(*y0, w), px(*x1, w), px(*y1, w));
        paint(&mut mask, |x, y| x >= left && x < right && y >= top && y < bottom);
    }
    if let Some(word) = overlay.word {
        let glyphs = glyphs.ok_or("a watermark word needs the glyph mask to draw it")?;
        let letters = letters(glyphs, px(word.width, w));
        let (left, top) = (px(word.x, w), px(word.y, w));
        paint(&mut mask, |x, y| {
            let (lx, ly) = (x - left, y - top);
            u32::try_from(lx)
                .ok()
                .zip(u32::try_from(ly).ok())
                .is_some_and(|(lx, ly)| {
                    lx < letters.width() && ly < letters.height() && letters.get_pixel(lx, ly).0[0] == 255
                })
        });
    }
    Ok(mask)
}

fn paint(mask: &mut GrayImage, inside: impl Fn(i64, i64) -> bool) {
    for (x, y, p) in mask.enumerate_pixels_mut() {
        if inside(i64::from(x), i64::from(y)) {
            *p = Luma([255]);
        }
    }
}

/// The glyph mask scaled to `width` (aspect kept), as a hard 0/255 mask.
fn letters(glyphs: &GrayImage, width: i64) -> GrayImage {
    let width = u32::try_from(width.max(1)).unwrap_or(1);
    let height = (f64::from(width) * f64::from(glyphs.height()) / f64::from(glyphs.width())).round_ties_even();
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a positive height of a few pixels"
    )]
    let height = (height as u32).max(1);
    let mut scaled = image::imageops::resize(glyphs, width, height, FilterType::Triangle);
    for p in scaled.pixels_mut() {
        p.0[0] = if p.0[0] >= 128 { 255 } else { 0 };
    }
    scaled
}

/// Every channel unblended from white at `alpha`.
fn unblend(card: &RgbImage, alpha: f64) -> RgbImage {
    let lut: Vec<u8> = (0..=255u8)
        .map(|v| {
            let original = ((f64::from(v) - 255.0 * alpha) / (1.0 - alpha))
                .round_ties_even()
                .clamp(0.0, 255.0);
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "clamped to 0..=255"
            )]
            let byte = original as u8;
            byte
        })
        .collect();
    let mut out = card.clone();
    for p in out.pixels_mut() {
        p.0 = p.0.map(|c| lut[usize::from(c)]);
    }
    out
}

/// `top` where `weight` is 255, `bottom` where it is 0, blended between.
fn composite(top: &RgbImage, bottom: &RgbImage, weight: &GrayImage) -> RgbImage {
    let mut out = bottom.clone();
    for (x, y, p) in out.enumerate_pixels_mut() {
        let w = u16::from(weight.get_pixel(x, y).0[0]);
        let t = top.get_pixel(x, y).0;
        let mix = |a: u8, b: u8| u8::try_from((u16::from(a) * w + u16::from(b) * (255 - w) + 127) / 255).unwrap_or(255);
        *p = Rgb([mix(t[0], p.0[0]), mix(t[1], p.0[1]), mix(t[2], p.0[2])]);
    }
    out
}

/// Pillow's `BoxBlur(0.5)`: weights ¼, ½, ¼ across and down.
fn box_blur_half(mask: &GrayImage) -> GrayImage {
    let (w, h) = mask.dimensions();
    let at = |img: &GrayImage, x: i64, y: i64| {
        let cx = u32::try_from(x.clamp(0, i64::from(w) - 1)).unwrap_or(0);
        let cy = u32::try_from(y.clamp(0, i64::from(h) - 1)).unwrap_or(0);
        u32::from(img.get_pixel(cx, cy).0[0])
    };
    let pass = |img: &GrayImage, dx: i64, dy: i64| {
        GrayImage::from_fn(w, h, |x, y| {
            let (x, y) = (i64::from(x), i64::from(y));
            let sum = at(img, x - dx, y - dy) + 2 * at(img, x, y) + at(img, x + dx, y + dy);
            Luma([u8::try_from((sum + 2) / 4).unwrap_or(255)])
        })
    };
    pass(&pass(mask, 1, 0), 0, 1)
}

/// The band along the mask's edges: grown minus shrunk by [`SEAM_RADIUS`].
fn edge_band(mask: &GrayImage) -> GrayImage {
    let grown = morphology::dilate(mask, Norm::LInf, SEAM_RADIUS);
    let shrunk = morphology::erode(mask, Norm::LInf, SEAM_RADIUS);
    GrayImage::from_fn(mask.width(), mask.height(), |x, y| {
        Luma([grown.get_pixel(x, y).0[0].saturating_sub(shrunk.get_pixel(x, y).0[0])])
    })
}

/// Paints the masked pixels (grown to cover their antialiased edge) from the rest: blur and put the known pixels
/// back, over and over, with a shrinking blur so wide strokes fill first and the seam stays soft.
fn fill(card: &RgbImage, mask: &GrayImage) -> RgbImage {
    let hole = morphology::dilate(mask, Norm::LInf, 2);
    let mut out = card.clone();
    for sigma in FILL_RADII {
        for _ in 0..FILL_PASSES {
            out = composite(&imageproc::filter::gaussian_blur_f32(&out, sigma), card, &hole);
        }
    }
    out
}
