/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:35:25.150296
+ Revised: 	2026/12/07 00:20:23.064015
*/

//! The card's size and its fixed colours, the same as `share/render.py`.

use tiny_skia::Color;

/// Card width in pixels.
pub const WIDTH: u32 = 1080;
/// Card height in pixels.
pub const HEIGHT: u32 = 1350;
/// The margin around everything.
pub const PAD: f32 = 64.0;

/// An opaque colour as its red, green and blue bytes.
pub type Rgb = [u8; 3];

const fn rgb(r: u8, g: u8, b: u8) -> Rgb {
    [r, g, b]
}

/// The colour tiny-skia paints with.
#[must_use]
pub fn color([r, g, b]: Rgb) -> Color {
    Color::from_rgba8(r, g, b, 255)
}

/// The sea behind everything.
pub const BG: Rgb = rgb(13, 22, 38);
/// Panels on it.
pub const PANEL: Rgb = rgb(24, 37, 60);
/// Raised things on panels: tiles, tracks, empty portraits.
pub const PANEL_HI: Rgb = rgb(33, 50, 80);
/// Main text.
pub const FG: Rgb = rgb(236, 240, 245);
/// Secondary text.
pub const DIM: Rgb = rgb(146, 162, 186);
/// The gold accent.
pub const ACCENT: Rgb = rgb(245, 190, 60);
/// A won round.
pub const WON: Rgb = rgb(72, 199, 120);
/// A lost round.
pub const LOST: Rgb = rgb(235, 82, 82);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_colour_is_its_three_bytes_painted_opaque() {
        assert_eq!(rgb(1, 2, 3), [1, 2, 3]);
        assert_eq!(color(ACCENT), Color::from_rgba8(245, 190, 60, 255));
    }
}
