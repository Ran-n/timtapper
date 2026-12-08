/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 22:26:22.036357
+ Revised: 	2026/12/08 16:42:30.949781
*/

//! Drawing text: placed by Pillow's anchors and laid glyph by glyph with `ab_glyph`'s coverage over the canvas.

use ab_glyph::{Font, ScaleFont};
use tiny_skia::{Color, Pixmap, PremultipliedColorU8};

use crate::text::{Weight, font, metrics, scale, width};

/// Where a text's anchor point sits on it, as Pillow's two-letter anchors: horizontally its left end, middle or right
/// end; vertically the ascender line, the middle between ascender and descender, or the baseline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Anchor {
    /// `la`: left end, ascender line.
    LeftTop,
    /// `lm`: left end, middle.
    LeftMiddle,
    /// `mm`: centre, middle.
    Centre,
    /// `ra`: right end, ascender line.
    RightTop,
    /// `rm`: right end, middle.
    RightMiddle,
    /// `rs`: right end, baseline.
    RightBaseline,
}

/// What to draw: the text's weight, size and colour, and its anchor.
#[derive(Debug, Clone, Copy)]
pub struct Style {
    /// The weight.
    pub weight: Weight,
    /// The em size in pixels.
    pub size: f32,
    /// The colour.
    pub color: Color,
    /// Where `(x, y)` is on the text.
    pub anchor: Anchor,
}

/// Draws `s` anchored at `(x, y)`; returns its width.
pub fn draw(pixmap: &mut Pixmap, s: &str, style: &Style, (x, y): (f32, f32)) -> f32 {
    let w = width(s, style.weight, style.size);
    let (ascent, descent) = metrics(style.weight, style.size);
    let left = match style.anchor {
        Anchor::LeftTop | Anchor::LeftMiddle => x,
        Anchor::Centre => x - w / 2.0,
        Anchor::RightTop | Anchor::RightMiddle | Anchor::RightBaseline => x - w,
    };
    let baseline = match style.anchor {
        Anchor::LeftTop | Anchor::RightTop => y + ascent,
        Anchor::LeftMiddle | Anchor::Centre | Anchor::RightMiddle => y + (ascent - descent) / 2.0,
        Anchor::RightBaseline => y,
    };
    glyphs(pixmap, s, style, (left, baseline));
    w
}

fn glyphs(pixmap: &mut Pixmap, s: &str, style: &Style, (x, baseline): (f32, f32)) {
    let px = scale(style.weight, style.size);
    let scaled = font(style.weight).as_scaled(px);
    let mut caret = x;
    let mut last = None;
    for c in s.chars() {
        let id = scaled.glyph_id(c);
        if let Some(prev) = last {
            caret += scaled.kern(prev, id);
        }
        let glyph = id.with_scale_and_position(px, ab_glyph::point(caret, baseline));
        if let Some(outline) = scaled.outline_glyph(glyph) {
            let bounds = outline.px_bounds();
            outline.draw(|gx, gy, coverage| {
                let at = (bounds.min.x + f32_from(gx), bounds.min.y + f32_from(gy));
                blend(pixmap, at, style.color, coverage);
            });
        }
        caret += scaled.h_advance(id);
        last = Some(id);
    }
}

fn f32_from(v: u32) -> f32 {
    u16::try_from(v).map_or(f32::MAX, f32::from)
}

/// Mixes `color` into the pixel at `(x, y)` by `coverage` (0 to 1), over what is there.
fn blend(pixmap: &mut Pixmap, (x, y): (f32, f32), color: Color, coverage: f32) {
    if coverage <= 0.0 {
        return; // nothing to mix (most of a glyph's box): skip the work; a point off the left or top is no index
    }
    let width = pixmap.width();
    let (Some(col), Some(row)) = (to_index(x), to_index(y)) else {
        return;
    };
    if col >= width || row >= pixmap.height() {
        return;
    }
    let index = (row * width + col) as usize;
    let alpha = coverage.min(1.0) * color.alpha();
    let under = pixmap.pixels()[index];
    let mix = |src: f32, dst: u8| to_channel(src * 255.0 * alpha + f32::from(dst) * (1.0 - alpha));
    let mixed = PremultipliedColorU8::from_rgba(
        mix(color.red(), under.red()),
        mix(color.green(), under.green()),
        mix(color.blue(), under.blue()),
        255,
    );
    if let Some(mixed) = mixed {
        pixmap.pixels_mut()[index] = mixed;
    }
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "checked non-negative, pixel range"
)]
fn to_index(v: f32) -> Option<u32> {
    (0.0..65_536.0).contains(&v).then_some(v as u32)
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamped to 0..=255 first"
)]
fn to_channel(v: f32) -> u8 {
    v.round().clamp(0.0, 255.0) as u8
}

#[cfg(test)]
mod tests;
