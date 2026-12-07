/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 22:26:21.976183
+ Revised: 	2026/12/05 22:26:54.557543
*/

//! The card's canvas: Pillow's drawing calls over tiny-skia. Boxes are `(x0, y0, x1, y1)` with both corners inside,
//! as Pillow's; rounded corners are true quarter circles; pictures are pasted through an optional rounded mask.

use image::{RgbaImage, imageops::FilterType};
use tiny_skia::{FillRule, IntSize, Mask, Paint, Path, PathBuilder, Pixmap, PixmapPaint, Rect, Transform};

use crate::{
    RenderError,
    glyphs::{self, Anchor, Style},
    palette::{BG, HEIGHT, Rgb, WIDTH, color},
    text::Weight,
};

/// A box with both corners inside it, as Pillow's.
pub type Bounds = (f32, f32, f32, f32);

/// Bezier handle length for a quarter circle, as a fraction of its radius.
const KAPPA: f32 = 0.552_284_8;

/// The canvas a card is drawn on.
pub struct Canvas {
    pixmap: Pixmap,
}

impl Canvas {
    /// A card-sized canvas filled with the sea.
    ///
    /// # Errors
    /// [`RenderError::Canvas`] when it can't be allocated.
    pub fn new() -> Result<Self, RenderError> {
        let mut pixmap = Pixmap::new(WIDTH, HEIGHT).ok_or(RenderError::Canvas)?;
        pixmap.fill(color(BG));
        Ok(Self { pixmap })
    }

    /// The card as PNG bytes.
    ///
    /// # Errors
    /// [`RenderError::Encode`] when encoding fails.
    pub fn png(&self) -> Result<Vec<u8>, RenderError> {
        self.pixmap.encode_png().map_err(|e| RenderError::Encode(e.to_string()))
    }

    /// Fills `bounds` with corners of `radius`.
    pub fn rounded(&mut self, bounds: Bounds, radius: f32, fill: Rgb) {
        if let Some(path) = rounded_path(bounds, radius) {
            self.pixmap
                .fill_path(&path, &paint(fill), FillRule::Winding, Transform::identity(), None);
        }
    }

    /// Fills the ellipse inside `bounds`.
    pub fn ellipse(&mut self, (x0, y0, x1, y1): Bounds, fill: Rgb) {
        let Some(rect) = Rect::from_ltrb(x0, y0, x1 + 1.0, y1 + 1.0) else {
            return;
        };
        if let Some(path) = PathBuilder::from_oval(rect) {
            self.pixmap
                .fill_path(&path, &paint(fill), FillRule::Winding, Transform::identity(), None);
        }
    }

    /// Fills `bounds`, only where `clip` (a rounded box) lets it.
    pub fn rect_clipped(&mut self, (x0, y0, x1, y1): Bounds, fill: Rgb, clip: (Bounds, f32)) {
        let (Some(rect), Some(mask)) = (Rect::from_ltrb(x0, y0, x1 + 1.0, y1 + 1.0), mask(clip)) else {
            return;
        };
        self.pixmap
            .fill_rect(rect, &paint(fill), Transform::identity(), Some(&mask));
    }

    /// Draws `s` in `weight` at `size` px in `fill`, `anchor` at `at`; returns its width.
    pub fn text(
        &mut self,
        at: (f32, f32),
        s: &str,
        ((weight, size), (fill, anchor)): ((Weight, f32), (Rgb, Anchor)),
    ) -> f32 {
        let style = Style {
            weight,
            size,
            color: color(fill),
            anchor,
        };
        glyphs::draw(&mut self.pixmap, s, &style, at)
    }

    /// Pastes `picture` resized to `side`×`side` with its top-left at `(x, y)`, through a rounded mask of `radius`
    /// when given; its own transparency is kept.
    pub fn paste(&mut self, picture: &RgbaImage, (x, y): (f32, f32), (side, radius): (u32, Option<f32>)) {
        let resized = image::imageops::resize(picture, side, side, FilterType::Lanczos3);
        let Some(source) = to_pixmap(&resized) else { return };
        let extent = f32::from(u16::try_from(side).unwrap_or(u16::MAX)) - 1.0;
        let clip = radius.and_then(|r| mask(((x, y, x + extent, y + extent), r)));
        self.pixmap.draw_pixmap(
            px(x),
            px(y),
            source.as_ref(),
            &PixmapPaint::default(),
            Transform::identity(),
            clip.as_ref(),
        );
    }
}

fn paint(fill: Rgb) -> Paint<'static> {
    let mut paint = Paint::default();
    paint.set_color(color(fill));
    paint.anti_alias = true;
    paint
}

/// A canvas-sized mask open inside the rounded box.
fn mask((bounds, radius): (Bounds, f32)) -> Option<Mask> {
    let mut mask = Mask::new(WIDTH, HEIGHT)?;
    mask.fill_path(
        &rounded_path(bounds, radius)?,
        FillRule::Winding,
        true,
        Transform::identity(),
    );
    Some(mask)
}

/// The outline of `bounds` with quarter-circle corners of `radius` (at most half its shorter side).
fn rounded_path((left, top, x1, y1): Bounds, radius: f32) -> Option<Path> {
    let (right, bottom) = (x1 + 1.0, y1 + 1.0);
    let radius = radius.min((right - left) / 2.0).min((bottom - top) / 2.0).max(0.0);
    let k = radius * (1.0 - KAPPA);
    let mut pb = PathBuilder::new();
    pb.move_to(left + radius, top);
    pb.line_to(right - radius, top);
    pb.cubic_to(right - k, top, right, top + k, right, top + radius);
    pb.line_to(right, bottom - radius);
    pb.cubic_to(right, bottom - k, right - k, bottom, right - radius, bottom);
    pb.line_to(left + radius, bottom);
    pb.cubic_to(left + k, bottom, left, bottom - k, left, bottom - radius);
    pb.line_to(left, top + radius);
    pb.cubic_to(left, top + k, left + k, top, left + radius, top);
    pb.close();
    pb.finish()
}

/// `picture` as a tiny-skia pixmap (premultiplied).
fn to_pixmap(picture: &RgbaImage) -> Option<Pixmap> {
    let data = picture
        .pixels()
        .flat_map(|p| {
            let [r, g, b, a] = p.0;
            let pre = |c: u8| u8::try_from((u16::from(c) * u16::from(a) + 127) / 255).unwrap_or(255);
            [pre(r), pre(g), pre(b), a]
        })
        .collect();
    Pixmap::from_vec(data, IntSize::from_wh(picture.width(), picture.height())?)
}

#[expect(clippy::cast_possible_truncation, reason = "a position on a 1080×1350 card")]
fn px(v: f32) -> i32 {
    v.round() as i32
}
