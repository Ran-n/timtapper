/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 22:26:21.353815
+ Revised: 	2026/12/05 21:44:38.909760
*/

//! What a card is drawn from besides its numbers: the leaders it shows (name, colours, portrait) and the reader's
//! language. Texts are looked up by their English wording, the same keys as the Python app's catalogues.

use std::collections::BTreeMap;

use image::RgbImage;
use timtapper_events::LeaderRef;
use timtapper_i18n::{Translate, fill};

/// A leader as a card shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct CardLeader {
    /// The card code, e.g. `"OP01-001"`.
    pub code: String,
    /// The character's name.
    pub name: String,
    /// Its card colours, in the card's order.
    pub colors: Vec<String>,
    /// Its face; `None` when there is no picture yet (drawn as an empty framed tile).
    pub portrait: Option<RgbImage>,
}

/// The leaders a card may show, by code.
pub type Leaders = BTreeMap<String, CardLeader>;

/// The leaders and the language a card is drawn with.
#[derive(Clone, Copy)]
pub struct Context<'a> {
    /// Every leader the card shows; one missing is drawn as an unknown leader.
    pub leaders: &'a Leaders,
    /// The reader's language.
    pub tr: Translate<'a>,
}

impl Context<'_> {
    /// `key` in the reader's language.
    pub(crate) fn t(&self, key: &str) -> String {
        (self.tr)(key)
    }

    /// `key` in the reader's language with each `{name}` replaced by its value.
    pub(crate) fn tf(&self, key: &str, values: &[(&str, &str)]) -> String {
        fill(&self.t(key), values)
    }

    /// The leader `reference` points at, when the card knows it.
    pub(crate) fn leader(&self, reference: Option<&LeaderRef>) -> Option<&CardLeader> {
        reference.and_then(|r| self.leaders.get(&r.code))
    }
}
