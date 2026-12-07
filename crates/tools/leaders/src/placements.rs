/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:23.837298
+ Revised: 	2026/12/05 22:26:55.296349
*/

//! The hand-made placements the builder crops with: each card's face boxes (`data/portrait_crops.json`) and the
//! watermarks to lift (`data/portrait_overlays.json`), both carried over from the Python builder.

use std::collections::BTreeMap;

use serde::Deserialize;
use timtapper_catalog::portrait::Face;

use crate::overlay::{Overlay, WATERMARK_ALPHA, Word};

/// One face `[cx, cy, side]`, or one per character for a card showing several.
#[derive(Deserialize)]
#[serde(untagged)]
enum FacesJson {
    One([f64; 3]),
    Many(Vec<[f64; 3]>),
}

/// Letter boxes, or the whole word with an optional `"opaque": true`.
#[derive(Deserialize)]
#[serde(untagged)]
enum OverlayJson {
    Boxes(Vec<[f64; 4]>),
    Word {
        word: [f64; 3],
        #[serde(default)]
        opaque: bool,
    },
}

fn face([cx, cy, side]: [f64; 3]) -> Face {
    Face { cx, cy, side }
}

/// Card code to its faces.
///
/// # Errors
/// JSON not in this format.
pub fn parse_faces(json: &str) -> Result<BTreeMap<String, Vec<Face>>, String> {
    let raw: BTreeMap<String, FacesJson> = serde_json::from_str(json).map_err(|e| format!("face placements: {e}"))?;
    Ok(raw
        .into_iter()
        .map(|(code, faces)| {
            let faces = match faces {
                FacesJson::One(b) => vec![face(b)],
                FacesJson::Many(boxes) => boxes.into_iter().map(face).collect(),
            };
            (code, faces)
        })
        .collect())
}

/// Card code to its watermark.
///
/// # Errors
/// JSON not in this format.
pub fn parse_overlays(json: &str) -> Result<BTreeMap<String, Overlay>, String> {
    let raw: BTreeMap<String, OverlayJson> = serde_json::from_str(json).map_err(|e| format!("overlays: {e}"))?;
    Ok(raw
        .into_iter()
        .map(|(code, overlay)| {
            let overlay = match overlay {
                OverlayJson::Boxes(boxes) => Overlay {
                    boxes,
                    word: None,
                    alpha: WATERMARK_ALPHA,
                },
                OverlayJson::Word {
                    word: [x, y, width],
                    opaque,
                } => Overlay {
                    boxes: Vec::new(),
                    word: Some(Word { x, y, width }),
                    alpha: if opaque { 1.0 } else { WATERMARK_ALPHA },
                },
            };
            (code, overlay)
        })
        .collect())
}
