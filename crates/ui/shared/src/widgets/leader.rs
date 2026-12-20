/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:46.310993
+ Revised: 	2026/12/20 17:15:20.561472
*/

//! How a leader shows on screen (the Python app's (1.5.0) `ui/widgets.py`): its colour stripes, its face framed in its
//! colours, the joker that stands in for a bye, and the row that puts them beside its name. Where a face's picture
//! comes from is the app's business ([`crate::Portraits`]).

use dioxus::prelude::*;
use timtapper_catalog::{Leader, leader_hues};

use crate::{IconView, icons, use_portraits};

const BYE_JOKER: Asset = asset!("/assets/bye_joker.png");

/// The frame width: readable at every size without eating the face (56 px gives 3, 32 px gives 2).
#[must_use]
pub fn portrait_border(size: f64) -> f64 {
    (size / 16.0).floor().max(2.0)
}

/// A CSS background for `colors`: one colour solid, more as equal hard-edged bands from top to bottom.
#[must_use]
#[expect(clippy::cast_precision_loss, reason = "a leader has at most a handful of colours")]
pub fn color_bands(colors: &[String], direction: &str) -> String {
    let refs: Vec<&str> = colors.iter().map(String::as_str).collect();
    let hues = leader_hues(&refs);
    if let [only] = hues.as_slice() {
        return (*only).to_owned();
    }
    let step = 100.0 / hues.len() as f64;
    let stops: Vec<String> = hues
        .iter()
        .enumerate()
        .map(|(i, hue)| format!("{hue} {:.2}% {:.2}%", i as f64 * step, (i + 1) as f64 * step))
        .collect();
    format!("linear-gradient({direction}, {})", stops.join(", "))
}

/// Vertical stripes, one per leader colour: the app's leader "icon".
#[component]
pub fn ColorBar(
    colors: Vec<String>,
    #[props(default = 28.0)] height: f64,
    #[props(default = 8.0)] width: f64,
) -> Element {
    let fill = color_bands(&colors, "to bottom");
    rsx! { span { class: "color-bar", width: "{width}px", height: "{height}px", background: "{fill}" } }
}

/// The leader's face cropped from its card, framed in its colours (the outer size stays `size`). No leader: an
/// unframed silhouette. No picture yet: a framed silhouette.
#[component]
pub fn LeaderPortrait(leader: Option<Leader>, #[props(default = 32.0)] size: f64) -> Element {
    let portraits = use_portraits();
    let radius = (size / 4.0).floor();
    let Some(leader) = leader else {
        return rsx! { Face { src: None, size, radius } };
    };
    let border = portrait_border(size);
    let fill = color_bands(&leader.colors, "to bottom");
    let src = portraits.src(&leader.code);
    rsx! {
        span {
            class: "portrait-frame",
            "data-testid": "portrait-frame",
            width: "{size}px",
            height: "{size}px",
            border_radius: "{radius}px",
            padding: "{border}px",
            background: "{fill}",
            Face { src, size: size - 2.0 * border, radius: radius - border }
        }
    }
}

#[component]
fn Face(src: Option<String>, size: f64, radius: f64) -> Element {
    rsx! {
        span { class: "portrait-face", style: "width: {size}px; height: {size}px; border-radius: {radius}px;",
            if let Some(src) = src {
                img { src, width: "{size}", height: "{size}", alt: "" }
            } else {
                IconView { icon: icons::PERSON_ROUNDED, size: size * 0.6, color: "var(--fg-muted)" }
            }
        }
    }
}

/// A bye's stand-in for a portrait: a joker's hat (an opponent never played), framed in the top-cut gold.
#[component]
pub fn ByePortrait(#[props(default = 32.0)] size: f64) -> Element {
    let border = portrait_border(size);
    let radius = (size / 4.0).floor();
    let inner = size - 2.0 * border;
    rsx! {
        span {
            class: "portrait-frame bye",
            "data-testid": "bye-portrait",
            style: "width: {size}px; height: {size}px; border-radius: {radius}px; padding: {border}px;",
            span { class: "portrait-face", style: "width: {inner}px; height: {inner}px; border-radius: {radius - border}px;",
                img { src: BYE_JOKER, width: "{inner}", height: "{inner}", alt: "" }
            }
        }
    }
}

/// `name` with line-break chances after ".", '"' and "&", so a name without spaces ("Monkey.D.Dragon") wraps
/// between its parts rather than mid-word. Invisible when it fits on one line.
#[must_use]
pub fn breakable(name: &str) -> String {
    const ZERO_WIDTH_SPACE: char = '\u{200b}';
    let mut out = String::with_capacity(name.len() + 8);
    let mut chars = name.chars().peekable();
    while let Some(c) = chars.next() {
        out.push(c);
        let next_is_text = chars.peek().is_some_and(|n| !n.is_whitespace());
        if matches!(c, '.' | '"' | '&') && next_is_text {
            out.push(ZERO_WIDTH_SPACE);
        }
    }
    out
}

/// How a [`LeaderRow`] draws its leader.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RowLook {
    /// The name's font size.
    pub size: f64,
    /// The portrait's size; the font size plus 16 when `None`.
    pub portrait: Option<f64>,
    /// Show the short name ("Kid") instead of the full one.
    pub short: bool,
    /// Hide the card code under the name.
    pub hide_code: bool,
}

/// Colour stripes, portrait and name (with the card code under it). Never cuts a name: a long one wraps.
#[component]
pub fn LeaderRow(leader: Option<Leader>, placeholder: String, #[props(default)] look: RowLook) -> Element {
    let size = if look.size > 0.0 { look.size } else { 16.0 };
    let portrait = look.portrait.unwrap_or(size + 16.0);
    let colors = leader.as_ref().map(|l| l.colors.clone()).unwrap_or_default();
    let shown = leader.as_ref().map_or(placeholder, |l| {
        breakable(if look.short { l.short_name() } else { &l.name })
    });
    let code = leader
        .as_ref()
        .filter(|l| !look.hide_code && !l.is_stand_in())
        .map(|l| l.code.clone());
    let muted = if leader.is_some() { "" } else { " muted" };
    rsx! {
        span { class: "leader-row",
            ColorBar { colors, height: portrait }
            LeaderPortrait { leader: leader.clone(), size: portrait }
            span { class: "leader-texts",
                span { class: "leader-name{muted}", style: "font-size: {size}px;", "{shown}" }
                if let Some(code) = code {
                    span { class: "leader-code", style: "font-size: {size - 4.0}px;", "{code}" }
                }
            }
        }
    }
}
