/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:07.377503
+ Revised: 	2026/12/05 21:44:35.269304
*/

//! Leader portraits: a small square crop of a leader card's art, as `catalog/portraits.py` makes them. The face sits
//! in the upper middle of most cards; a card showing several characters gets one vertical strip per face.

use std::io::Cursor;

use image::{ImageReader, RgbImage, imageops::FilterType};

use crate::is_card_code;

/// The portrait's side in pixels: about the source pixels in a face crop (cards are 600 px wide), and enough for
/// 56 dp at 3x density.
pub const SIZE: u32 = 160;

/// Where a card's face is: a square's centre and side, all as fractions of the card's width.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Face {
    /// The centre's x.
    pub cx: f64,
    /// The centre's y.
    pub cy: f64,
    /// The square's side.
    pub side: f64,
}

/// For a card with no hand-placed face: the upper middle, where most leader art puts the face, clear of the power
/// number and the "SAMPLE" watermark.
pub const DEFAULT_FACE: Face = Face {
    cx: 0.41,
    cy: 0.31,
    side: 0.46,
};

/// Why a portrait couldn't be made.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PortraitError {
    /// The code isn't shaped like a card code, so it can't name a file.
    #[error("not a card code: {0:?}")]
    NotACardCode(String),
    /// The downloaded bytes aren't an image this app reads (or one too big to decode safely).
    #[error("not an image: {0}")]
    NotAnImage(String),
    /// No face was given.
    #[error("no face to crop")]
    NoFace,
    /// The portrait couldn't be encoded.
    #[error("could not encode the portrait: {0}")]
    Encode(String),
}

/// The portrait's file name, `<code>.webp`. A code restored from a backup is the user's input, and `"../x"` would
/// name a file outside the portrait folders, so anything not shaped like a card code is refused.
///
/// # Errors
/// [`PortraitError::NotACardCode`].
pub fn filename(code: &str) -> Result<String, PortraitError> {
    if is_card_code(code) {
        Ok(format!("{code}.webp"))
    } else {
        Err(PortraitError::NotACardCode(code.to_owned()))
    }
}

/// Card image bytes made into a `size`×`size` portrait: with n faces, face i fills strip i, a (side / n) × side box
/// centred on it and kept inside the card. Decoding obeys the `image` crate's default memory limit, so one huge
/// download can't take the app down.
///
/// # Errors
/// [`PortraitError::NotAnImage`] for bytes that don't decode; [`PortraitError::NoFace`] for no face.
pub fn crop(card_image: &[u8], faces: &[Face], size: u32) -> Result<RgbImage, PortraitError> {
    let card = ImageReader::new(Cursor::new(card_image))
        .with_guessed_format()
        .map_err(|e| PortraitError::NotAnImage(e.to_string()))?
        .decode()
        .map_err(|e| PortraitError::NotAnImage(e.to_string()))?
        .to_rgb8();
    crop_image(&card, faces, size)
}

/// [`crop`] for a card already decoded.
///
/// # Errors
/// [`PortraitError::NoFace`] for no face.
pub fn crop_image(card: &RgbImage, faces: &[Face], size: u32) -> Result<RgbImage, PortraitError> {
    if faces.is_empty() {
        return Err(PortraitError::NoFace);
    }
    let strips = u32::try_from(faces.len()).map_err(|_| PortraitError::NoFace)?;
    let mut portrait = RgbImage::new(size, size);
    for (i, face) in (0..strips).zip(faces) {
        let (left, right) = (edge(i, size, strips), edge(i + 1, size, strips));
        let b = strip_box(card.dimensions(), *face, strips);
        let piece = image::imageops::crop_imm(card, b.x, b.y, b.width, b.height).to_image();
        let piece = image::imageops::resize(&piece, right - left, size, FilterType::Lanczos3);
        image::imageops::replace(&mut portrait, &piece, i64::from(left), 0);
    }
    Ok(portrait)
}

/// The portrait as a lossless WebP, the format the portrait folders hold.
///
/// # Errors
/// [`PortraitError::Encode`] if encoding fails.
pub fn encode_webp(portrait: &RgbImage) -> Result<Vec<u8>, PortraitError> {
    let mut out = Vec::new();
    image::codecs::webp::WebPEncoder::new_lossless(&mut out)
        .encode(
            portrait.as_raw(),
            portrait.width(),
            portrait.height(),
            image::ExtendedColorType::Rgb8,
        )
        .map_err(|e| PortraitError::Encode(e.to_string()))?;
    Ok(out)
}

/// A box in pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PixelBox {
    /// Left edge.
    pub x: u32,
    /// Top edge.
    pub y: u32,
    /// Width.
    pub width: u32,
    /// Height.
    pub height: u32,
}

/// One strip's box on a `card` (width, height): `face.side` tall, 1/`strips` of that wide, centred on the face and
/// moved inside the card. Rounds half to even, as Python's `round`, so the crops match the Python app's.
#[must_use]
pub fn strip_box(card: (u32, u32), face: Face, strips: u32) -> PixelBox {
    let (w, h) = (f64::from(card.0), f64::from(card.1));
    let height = round(face.side * w).min(w).min(h);
    let width = round(height / f64::from(strips));
    let x = round(face.cx * w - width / 2.0).max(0.0).min(w - width);
    let y = round(face.cy * w - height / 2.0).max(0.0).min(h - height);
    PixelBox {
        x: to_px(x),
        y: to_px(y),
        width: to_px(width),
        height: to_px(height),
    }
}

fn edge(i: u32, size: u32, strips: u32) -> u32 {
    to_px(round(f64::from(i) * f64::from(size) / f64::from(strips)))
}

fn round(v: f64) -> f64 {
    v.round_ties_even()
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "every caller passes a whole, non-negative pixel count no bigger than an image side"
)]
fn to_px(v: f64) -> u32 {
    v.max(0.0) as u32
}
