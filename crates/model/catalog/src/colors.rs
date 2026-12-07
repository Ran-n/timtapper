/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:02:26.079555
+ Revised: 	2026/12/05 21:44:34.820327
*/

//! OPTCG card colours as every leader is drawn in them: portrait frames, colour bars, filter dots and the share
//! cards, so a leader looks the same on screen and in a shared image. Game identity, so they stay the same in
//! light and dark. Ported from `core/card_colors.py`.

/// Each card colour's name (as the catalogue stores it) and its hue, `#rrggbb`.
pub const CARD_COLORS: [(&str, &str); 6] = [
    ("Red", "#d63031"),
    ("Green", "#27ae60"),
    ("Blue", "#2980cd"),
    ("Purple", "#8e44ad"),
    ("Black", "#46464a"),
    ("Yellow", "#f1c40f"),
];

/// The hue of a colour this release doesn't know, or of a leader with none.
pub const UNKNOWN_COLOR: &str = "#5a6270";

/// `#rrggbb` (the `#` optional) as red, green and blue; `None` when it isn't six hex digits.
#[must_use]
pub fn rgb(hex_color: &str) -> Option<[u8; 3]> {
    let h = hex_color.strip_prefix('#').unwrap_or(hex_color);
    if h.len() != 6 || !h.is_ascii() {
        return None;
    }
    let part = |at: usize| u8::from_str_radix(&h[at..at + 2], 16).ok();
    Some([part(0)?, part(2)?, part(4)?])
}

/// The hues a leader is framed in, one per card colour in order; unknown colours, or none, give [`UNKNOWN_COLOR`].
#[must_use]
pub fn leader_hues(colors: &[&str]) -> Vec<&'static str> {
    let hues: Vec<&'static str> = colors.iter().map(|c| hue(c)).collect();
    if hues.is_empty() { vec![UNKNOWN_COLOR] } else { hues }
}

fn hue(color: &str) -> &'static str {
    CARD_COLORS
        .iter()
        .find(|(name, _)| *name == color)
        .map_or(UNKNOWN_COLOR, |(_, hue)| hue)
}
