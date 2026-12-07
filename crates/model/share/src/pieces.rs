/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 22:26:21.222373
+ Revised: 	2026/12/05 22:26:54.735665
*/

//! The small things every card draws, as `share/render.py`'s `Card` draws them and as the app shows them: a leader's
//! framed portrait, the bye's jester, the die, result pills, the turn-order keycap, the chooser chip and win bars.

use std::sync::OnceLock;

use image::RgbaImage;
use timtapper_events::GameResult;

use crate::{
    CardLeader,
    canvas::Canvas,
    die::{CORNER_RADIUS, LOST_PIPS, PIP_DIAMETER, WON_PIPS, pips},
    glyphs::Anchor,
    palette::{ACCENT, BG, FG, LOST, PANEL, PANEL_HI, Rgb, WON},
    text::{self, Weight},
};

static JOKER: &[u8] = include_bytes!("../../../../assets/bye_joker.png");

/// The bye's jester, decoded once.
fn joker() -> &'static RgbaImage {
    static JOKER_IMAGE: OnceLock<RgbaImage> = OnceLock::new();
    JOKER_IMAGE.get_or_init(|| {
        image::load_from_memory(JOKER)
            .unwrap_or_else(|e| panic!("the bundled jester is a PNG: {e}"))
            .to_rgba8()
    })
}

/// The colour a result is drawn in.
#[must_use]
pub fn result_color(result: GameResult) -> Rgb {
    match result {
        GameResult::Win => WON,
        GameResult::Loss => LOST,
    }
}

fn quarter(side: f32) -> f32 {
    (side / 4.0).floor()
}

fn border(side: f32) -> f32 {
    (side / 16.0).floor().max(3.0)
}

/// A leader's face in a frame of its colours (equal bands, top to bottom), as the app shows it. No leader: an empty
/// tile; no picture (a leader added after this release): an empty framed tile.
pub fn portrait(canvas: &mut Canvas, (x, y): (f32, f32), side: f32, leader: Option<&CardLeader>) {
    let outer = (x, y, x + side - 1.0, y + side - 1.0);
    let radius = quarter(side);
    let Some(leader) = leader else {
        canvas.rounded(outer, radius, PANEL_HI);
        return;
    };
    let names: Vec<&str> = leader.colors.iter().map(String::as_str).collect();
    let hues = timtapper_catalog::leader_hues(&names);
    let bands = f32::from(u16::try_from(hues.len()).unwrap_or(1).max(1));
    for (i, hue) in (0u16..).zip(&hues) {
        let fill = timtapper_catalog::rgb(hue).unwrap_or([90, 98, 112]);
        let top = y + (side * f32::from(i) / bands).floor();
        let bottom = y + (side * f32::from(i + 1) / bands).floor();
        canvas.rect_clipped((x, top, x + side - 1.0, bottom), fill, (outer, radius));
    }
    let b = border(side);
    let inner = side - 2.0 * b;
    let inner_box = (x + b, y + b, x + b + inner - 1.0, y + b + inner - 1.0);
    canvas.rounded(inner_box, radius - b, PANEL_HI);
    if let Some(face) = &leader.portrait {
        let face = image::DynamicImage::ImageRgb8(face.clone()).to_rgba8();
        canvas.paste(&face, (x + b, y + b), (px(inner), Some(radius - b)));
    }
}

/// A bye's stand-in for a portrait, as in the app: the jester's hat in a gold frame.
pub fn bye_portrait(canvas: &mut Canvas, (x, y): (f32, f32), side: f32) {
    let radius = quarter(side);
    canvas.rounded((x, y, x + side - 1.0, y + side - 1.0), radius, ACCENT);
    let b = border(side);
    let inner = side - 2.0 * b;
    canvas.rounded(
        (x + b, y + b, x + b + inner - 1.0, y + b + inner - 1.0),
        radius - b,
        PANEL_HI,
    );
    canvas.paste(joker(), (x + b, y + b), (px(inner), Some(radius - b)));
}

/// The die roll as the app shows it: a six on green when you won it, a one on red when you lost it.
pub fn die(canvas: &mut Canvas, (cx, cy): (f32, f32), side: f32, roll: GameResult) {
    let (x0, y0) = (cx - (side / 2.0).floor(), cy - (side / 2.0).floor());
    canvas.rounded(
        (x0, y0, x0 + side, y0 + side),
        (side * CORNER_RADIUS).round(),
        result_color(roll),
    );
    let r = side * PIP_DIAMETER / 2.0;
    for (px_, py_) in pips(if roll == GameResult::Win { WON_PIPS } else { LOST_PIPS }) {
        let (x, y) = (x0 + px_ * side, y0 + py_ * side);
        canvas.ellipse((x - r, y - r, x + r, y + r), BG);
    }
}

/// A rounded pill with `label` centred on it.
pub struct Pill<'a> {
    /// The text.
    pub label: &'a str,
    /// The pill's colour.
    pub fill: Rgb,
    /// The text's colour.
    pub fg: Rgb,
    /// The text size.
    pub size: f32,
    /// The narrowest the pill is.
    pub min_w: f32,
}

/// Draws `pill` centred on `(cx, cy)`.
pub fn pill(canvas: &mut Canvas, (cx, cy): (f32, f32), pill: &Pill<'_>) {
    let w = pill
        .min_w
        .max(text::width(pill.label, Weight::SemiBold, pill.size).floor() + 32.0);
    let h = pill.size + 22.0;
    let (hw, hh) = ((w / 2.0).floor(), (h / 2.0).floor());
    canvas.rounded((cx - hw, cy - hh, cx + hw, cy + hh), hh, pill.fill);
    canvas.text(
        (cx, cy),
        pill.label,
        ((Weight::SemiBold, pill.size), (pill.fg, Anchor::Centre)),
    );
}

/// Went first or second as the app shows it: a rounded square with the number knocked out of it.
pub fn keycap(canvas: &mut Canvas, (cx, cy): (f32, f32), digit: u8, side: f32) {
    let (x0, y0) = (cx - (side / 2.0).floor(), cy - (side / 2.0).floor());
    canvas.rounded((x0, y0, x0 + side, y0 + side), (side * 0.22).round(), FG);
    let digit_size = (side * 0.7).round();
    canvas.text(
        (cx, cy),
        &digit.to_string(),
        ((Weight::ExtraBold, digit_size), (PANEL, Anchor::Centre)),
    );
}

/// A small neutral badge with `label` in `fg`: who chose the turn order where no die decided it.
pub fn chip(canvas: &mut Canvas, (cx, cy): (f32, f32), (label, fg): (&str, Rgb), height: f32) {
    let w = 56.0f32.max(text::width(label, Weight::SemiBold, 22.0).floor() + 20.0);
    let (hw, hh) = ((w / 2.0).floor(), (height / 2.0).floor());
    canvas.rounded((cx - hw, cy - hh, cx + hw, cy + hh), (height / 3.0).floor(), PANEL_HI);
    canvas.text((cx, cy), label, ((Weight::SemiBold, 22.0), (fg, Anchor::Centre)));
}

/// A win-rate bar: a track, filled green from half up, red below.
pub fn bar(canvas: &mut Canvas, (x, y): (f32, f32), (w, h): (f32, f32), rate: Option<f64>) {
    let radius = (h / 2.0).floor();
    canvas.rounded((x, y, x + w, y + h), radius, PANEL_HI);
    if let Some(rate) = rate.filter(|r| *r > 0.0) {
        #[expect(clippy::cast_possible_truncation, reason = "a rate in 0..=1 times a bar width")]
        let fill_w = h.max((f64::from(w) * rate).floor() as f32);
        canvas.rounded(
            (x, y, x + fill_w, y + h),
            radius,
            result_color(if rate >= 0.5 { GameResult::Win } else { GameResult::Loss }),
        );
    }
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a side of a few hundred pixels"
)]
fn px(v: f32) -> u32 {
    v.max(1.0).round() as u32
}
