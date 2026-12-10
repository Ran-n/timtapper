/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 21:42:40.482518
+ Revised: 	2026/12/10 21:42:40.482518
*/

//! A bundled font, read with `skrifa` (`ttf-parser`, which `ab_glyph` reads with, is unmaintained: RUSTSEC-2026-0192)
//! and drawn with `ab_glyph`'s own rasterizer. The arithmetic is `ab_glyph`'s, step for step: the scale whose em is
//! the size, the outline's bounds over every point (control points too) as whole font units, the pixel box floored and
//! ceiled around the subpixel position, and the curves in the order the font holds them; so the cards' pixels are the
//! ones `ab_glyph` drew (the exact goldens in `tests/cards` pin them).

use ab_glyph_rasterizer::{Point, Rasterizer, point};
use skrifa::{
    FontRef, GlyphId, MetadataProvider,
    charmap::Charmap,
    instance::{LocationRef, Size},
    metrics::GlyphMetrics,
    outline::{DrawSettings, OutlineGlyphCollection, OutlinePen},
};

/// One bundled font, with its character map, advances and outlines ready.
pub(crate) struct Face {
    charmap: Charmap<'static>,
    advances: GlyphMetrics<'static>,
    outlines: OutlineGlyphCollection<'static>,
    units_per_em: f32,
    ascent: f32,
    descent: f32,
}

impl Face {
    /// Reads `bytes`, a font the app bundles; a broken one is a build mistake.
    pub(crate) fn new(bytes: &'static [u8]) -> Self {
        let font = FontRef::new(bytes).unwrap_or_else(|e| panic!("bundled font is valid: {e}"));
        let metrics = font.metrics(Size::unscaled(), LocationRef::default());
        Self {
            charmap: font.charmap(),
            advances: font.glyph_metrics(Size::unscaled(), LocationRef::default()),
            outlines: font.outline_glyphs(),
            units_per_em: f32::from(metrics.units_per_em),
            ascent: metrics.ascent,
            descent: metrics.descent,
        }
    }

    /// The pixels per font unit at `size` px (the em): `ab_glyph`'s scale, its ascent-to-descent height, over that
    /// height, as it computes it.
    pub(crate) fn factor(&self, size: f32) -> f32 {
        let height = self.ascent - self.descent;
        size * height / self.units_per_em / height
    }

    /// The ascent and descent (negative) at `size`.
    pub(crate) fn ascent_descent(&self, size: f32) -> (f32, f32) {
        let factor = self.factor(size);
        (factor * self.ascent, factor * self.descent)
    }

    /// The glyph for `c`, the font's missing-glyph box when it has none.
    pub(crate) fn glyph(&self, c: char) -> GlyphId {
        self.charmap.map(c).unwrap_or(GlyphId::NOTDEF)
    }

    /// How far the pen moves after `glyph` at `size`.
    pub(crate) fn advance(&self, glyph: GlyphId, size: f32) -> f32 {
        self.advances.advance_width(glyph).unwrap_or_default() * self.factor(size)
    }

    /// Draws `glyph` at `size` with its origin at `(x, baseline)`, calling `plot` with each pixel's place and
    /// coverage (0 to 1); a glyph with no outline (a space) draws nothing.
    pub(crate) fn draw(
        &self,
        (glyph, size): (GlyphId, f32),
        (x, baseline): (f32, f32),
        plot: impl FnMut(f32, f32, f32),
    ) {
        let Some(outline) = self.outlines.get(glyph) else {
            return;
        };
        let mut pen = Pen::default();
        if outline
            .draw(
                DrawSettings::unhinted(Size::unscaled(), LocationRef::default()),
                &mut pen,
            )
            .is_err()
        {
            return; // a glyph the font can't draw shows as nothing, as `ab_glyph` treats it
        }
        pen.rasterize(self.factor(size), point(x, baseline), plot);
    }
}

impl Pen {
    /// `ab_glyph`'s pixel box and rasterizing of the collected curves at `factor` pixels a font unit, with the origin
    /// at `position`; nothing for an empty or flat glyph.
    fn rasterize(&self, factor: f32, position: Point, mut plot: impl FnMut(f32, f32, f32)) {
        let Some((min, max)) = self.bounds() else {
            return;
        };
        let (x_trunc, x_fract) = (position.x.trunc(), position.x.fract());
        let (y_trunc, y_fract) = (position.y.trunc(), position.y.fract());
        let low = point(
            (min.x * factor + x_fract).floor() + x_trunc,
            (max.y * -factor + y_fract).floor() + y_trunc,
        );
        let high = point(
            (max.x * factor + x_fract).ceil() + x_trunc,
            (min.y * -factor + y_fract).ceil() + y_trunc,
        );
        let offset = position - low;
        let scale_up = |p: Point| point(p.x * factor, p.y * -factor) + offset;
        let mut rasterizer = Rasterizer::new(to_size(high.x - low.x), to_size(high.y - low.y));
        for curve in &self.outline {
            match *curve {
                Curve::Line(p0, p1) => rasterizer.draw_line(scale_up(p0), scale_up(p1)),
                Curve::Quad(p0, p1, p2) => rasterizer.draw_quad(scale_up(p0), scale_up(p1), scale_up(p2)),
                Curve::Cubic(p0, p1, p2, p3) => {
                    rasterizer.draw_cubic(scale_up(p0), scale_up(p1), scale_up(p2), scale_up(p3));
                }
            }
        }
        rasterizer.for_each_pixel_2d(|gx, gy, coverage| plot(low.x + to_f32(gx), low.y + to_f32(gy), coverage));
    }
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a glyph box's whole-pixel side, as ab_glyph"
)]
fn to_size(v: f32) -> usize {
    v as usize
}

fn to_f32(v: u32) -> f32 {
    u16::try_from(v).map_or(f32::MAX, f32::from)
}

/// One piece of an outline, in font units.
#[derive(Debug, Clone, Copy)]
enum Curve {
    Line(Point, Point),
    Quad(Point, Point, Point),
    Cubic(Point, Point, Point, Point),
}

/// Collects a glyph's curves as `ab_glyph`'s builder does (a contour closed with a line back to its start), and its
/// bounds over every point as `ttf-parser` takes them.
#[derive(Default)]
struct Pen {
    outline: Vec<Curve>,
    last: Option<Point>,
    start: Option<Point>,
    min: Option<Point>,
    max: Option<Point>,
}

impl Pen {
    fn extend(&mut self, x: f32, y: f32) {
        let min = self.min.unwrap_or(point(x, y));
        let max = self.max.unwrap_or(point(x, y));
        self.min = Some(point(min.x.min(x), min.y.min(y)));
        self.max = Some(point(max.x.max(x), max.y.max(y)));
    }

    /// The bounds as whole font units, as `ttf-parser` hands them to `ab_glyph`; none for an empty or flat glyph.
    fn bounds(&self) -> Option<(Point, Point)> {
        let (min, max) = (self.min?, self.max?);
        let whole = |v: f32| f32::from(to_unit(v));
        let (min, max) = (point(whole(min.x), whole(min.y)), point(whole(max.x), whole(max.y)));
        (min.x < max.x && min.y < max.y).then_some((min, max))
    }

    fn from(&self) -> Point {
        self.last.unwrap_or(point(0.0, 0.0))
    }
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "a font unit, which glyf stores as i16; ttf-parser's conversion"
)]
fn to_unit(v: f32) -> i16 {
    v as i16
}

impl OutlinePen for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.extend(x, y);
        self.last = Some(point(x, y));
        self.start = self.last;
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.extend(x, y);
        self.outline.push(Curve::Line(self.from(), point(x, y)));
        self.last = Some(point(x, y));
    }

    fn quad_to(&mut self, cx0: f32, cy0: f32, x: f32, y: f32) {
        self.extend(cx0, cy0);
        self.extend(x, y);
        self.outline
            .push(Curve::Quad(self.from(), point(cx0, cy0), point(x, y)));
        self.last = Some(point(x, y));
    }

    fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
        self.extend(cx0, cy0);
        self.extend(cx1, cy1);
        self.extend(x, y);
        self.outline
            .push(Curve::Cubic(self.from(), point(cx0, cy0), point(cx1, cy1), point(x, y)));
        self.last = Some(point(x, y));
    }

    fn close(&mut self) {
        if let Some(start) = self.start.take() {
            self.outline.push(Curve::Line(self.from(), start));
        }
    }
}
