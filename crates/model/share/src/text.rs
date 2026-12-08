/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 22:26:23.210971
+ Revised: 	2026/12/08 16:46:10.486431
*/

//! Text on the card: the bundled Poppins weights, sized by their em as Pillow sizes them (a 64 px font has a 64 px
//! em), measured with kerning, placed by Pillow's anchors, and drawn glyph by glyph with `ab_glyph`'s coverage.
//! Long text shrinks, then wraps between words (a word wider than the room between its letters); it is never cut
//! with "…" (the project spec). Drawing is in [`crate::glyphs`].

use std::sync::OnceLock;

use ab_glyph::{Font, FontRef, PxScale, ScaleFont};

/// The bundled Poppins weights.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weight {
    /// Body text.
    Regular,
    /// Labels and pills.
    SemiBold,
    /// Titles and big numbers.
    ExtraBold,
}

static REGULAR: &[u8] = include_bytes!("../../../../assets/fonts/Poppins-Regular.ttf");
static SEMI_BOLD: &[u8] = include_bytes!("../../../../assets/fonts/Poppins-SemiBold.ttf");
static EXTRA_BOLD: &[u8] = include_bytes!("../../../../assets/fonts/Poppins-ExtraBold.ttf");

/// The smallest size text shrinks to when nothing else makes it fit.
const FLOOR: f32 = 8.0;

pub(crate) fn font(weight: Weight) -> &'static FontRef<'static> {
    static FONTS: OnceLock<[FontRef<'static>; 3]> = OnceLock::new();
    let fonts = FONTS.get_or_init(|| {
        let load = |bytes| FontRef::try_from_slice(bytes).unwrap_or_else(|e| panic!("bundled font is valid: {e}"));
        [load(REGULAR), load(SEMI_BOLD), load(EXTRA_BOLD)]
    });
    &fonts[weight as usize]
}

/// `ab_glyph` scales by the font's ascent-to-descent height; Pillow by its em. This is the scale whose em is `size`.
pub(crate) fn scale(weight: Weight, size: f32) -> PxScale {
    let f = font(weight);
    let em = f.units_per_em().unwrap_or(1000.0);
    PxScale::from(size * f.height_unscaled() / em)
}

/// How wide `s` is at `size` px, kerning included.
#[must_use]
pub fn width(s: &str, weight: Weight, size: f32) -> f32 {
    let scaled = font(weight).as_scaled(scale(weight, size));
    let mut last = None;
    let mut w = 0.0;
    for c in s.chars() {
        let id = scaled.glyph_id(c);
        if let Some(prev) = last {
            w += scaled.kern(prev, id);
        }
        w += scaled.h_advance(id);
        last = Some(id);
    }
    w
}

/// The font's ascent and descent at `size`, both positive, rounded up as `FreeType` reports them to Pillow.
pub(crate) fn metrics(weight: Weight, size: f32) -> (f32, f32) {
    let scaled = font(weight).as_scaled(scale(weight, size));
    (scaled.ascent().ceil(), (-scaled.descent()).ceil())
}

/// The sizes text may take: the largest first, shrinking in steps of 4 down to the smallest.
#[derive(Debug, Clone, Copy)]
pub struct Sizes {
    /// The size it is drawn at when it fits.
    pub largest: f32,
    /// The smallest it shrinks to before wrapping.
    pub smallest: f32,
}

impl Sizes {
    fn steps(self) -> impl Iterator<Item = f32> {
        std::iter::successors(Some(self.largest), move |s| {
            Some(s - 4.0).filter(|s| *s >= self.smallest)
        })
    }
}

/// The largest of `sizes` at which `s` fits in `max_w`; below the smallest when even that is too wide, so the text is
/// never cut.
#[must_use]
pub fn fit(s: &str, weight: Weight, sizes: Sizes, max_w: f32) -> f32 {
    sizes
        .steps()
        .find(|size| width(s, weight, *size) <= max_w)
        .unwrap_or_else(|| shrink_to_fit(&[s], weight, sizes.smallest, max_w))
}

/// The size at or below `from` at which every one of `lines` fits in `max_w`.
fn shrink_to_fit(lines: &[&str], weight: Weight, from: f32, max_w: f32) -> f32 {
    let mut size = from;
    while size > FLOOR && lines.iter().any(|l| width(l, weight, size) > max_w) {
        size -= 2.0;
    }
    size
}

/// The size and lines that show `s` whole in `max_w`: one line, shrinking down to the smallest size, then wrapping
/// between words into up to `max_lines`; text too long even then takes more lines at the smallest size (a word wider
/// than the room shrinks further), so the layout grows instead of the text being cut.
#[must_use]
pub fn wrap(s: &str, weight: Weight, sizes: Sizes, (max_w, max_lines): (f32, usize)) -> (f32, Vec<String>) {
    for allowed in 1..=max_lines {
        for size in sizes.steps() {
            let lines = word_lines(s, weight, size, max_w);
            if lines.len() <= allowed && lines.iter().all(|l| width(l, weight, size) <= max_w) {
                return (size, lines);
            }
        }
    }
    let lines = word_lines(s, weight, sizes.smallest, max_w);
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    let size = shrink_to_fit(&refs, weight, sizes.smallest, max_w);
    (size, word_lines(s, weight, size, max_w))
}

/// `s` broken between words into lines no wider than `max_w`; a word wider than that is broken between its
/// characters into lines of its own (a name with no space, 120 letters long, would otherwise run off the card).
fn word_lines(s: &str, weight: Weight, size: f32, max_w: f32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in s.split_whitespace() {
        match lines.last_mut() {
            Some(line) if width(&format!("{line} {word}"), weight, size) <= max_w => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.extend(pieces(word, weight, size, max_w)),
        }
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

/// `word` whole when it fits in `max_w`, else cut between characters into pieces that do (at least one character
/// each).
fn pieces(word: &str, weight: Weight, size: f32, max_w: f32) -> Vec<String> {
    let mut pieces = vec![String::new()];
    for c in word.chars() {
        let last = pieces.last_mut().expect("never empty");
        if !last.is_empty() && width(&format!("{last}{c}"), weight, size) > max_w {
            pieces.push(c.to_string());
        } else {
            last.push(c);
        }
    }
    pieces
}

#[cfg(test)]
mod tests;
