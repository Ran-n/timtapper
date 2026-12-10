/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:35:25.097091
+ Revised: 	2026/12/10 21:42:40.574320
*/

//! timtapper's share cards: 1080×1350 PNGs (Instagram's 4:5 portrait) in a fixed dark "open sea" palette, so a
//! shared image looks the same whoever receives it, drawn as `share/render.py` draws them: the event card, the
//! matchups card and the summary card. Texts are looked up through the reader's [`Translate`]; leaders arrive with
//! their colours and portraits in [`Leaders`], so rendering stays offline. Drawn with the bundled Poppins fonts (no
//! system fonts, so every target agrees). Text is never cut with "…": it shrinks, then wraps.

mod canvas;
mod context;
mod die;
mod event;
mod face;
mod glyphs;
mod header;
mod palette;
mod pieces;
mod rounds;
mod stats;
mod text;

pub use context::{CardLeader, Context, Leaders};
pub use die::{CORNER_RADIUS, LOST_PIPS, PIP_DIAMETER, WON_PIPS, pips};
pub use event::event_card;
pub use palette::{HEIGHT, WIDTH};
pub use stats::{StatsCard, matchups_card, summary_card};
pub use timtapper_i18n::Translate;

/// The card couldn't be drawn.
#[derive(Debug, thiserror::Error)]
pub enum RenderError {
    /// The canvas couldn't be allocated.
    #[error("could not allocate the card canvas")]
    Canvas,
    /// The PNG couldn't be encoded.
    #[error("could not encode the card: {0}")]
    Encode(String),
}
