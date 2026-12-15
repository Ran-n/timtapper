/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:46.196871
+ Revised: 	2026/12/15 15:01:56.356157
*/

//! The square slots a round row lines its facts up in (the Python app's (1.5.0) `ui/widgets.py`): the result, the turn,
//! the die roll, who chose the turn, and a best of 3's score. Each reads without colour too: letters, keycaps and pip
//! counts differ.

use dioxus::prelude::*;
use timtapper_events::GameResult;
use timtapper_share::{CORNER_RADIUS, LOST_PIPS, PIP_DIAMETER, WON_PIPS, pips};

use super::pill::soft_fill;
use crate::{Appearance, IconView, icons, use_appearance};

const MUTED_FILL: &str = "var(--surface-highest)";

/// A decided result's letter as the person reads it: W and L, or V and D in Spanish and Galician.
#[must_use]
pub fn result_letter(appearance: &Appearance, result: GameResult) -> String {
    match result {
        GameResult::Win => appearance.tr("W"),
        GameResult::Loss => appearance.tr("L"),
    }
}

/// The fill of a decided result.
#[must_use]
pub fn result_color(result: GameResult) -> &'static str {
    match result {
        GameResult::Win => "var(--success)",
        GameResult::Loss => "var(--error)",
    }
}

/// A slot's size in pixels.
#[derive(Clone, Copy, PartialEq)]
pub struct SlotSize {
    width: f64,
    height: f64,
}

impl SlotSize {
    /// A slot `width` by `height` pixels.
    #[must_use]
    pub fn new(width: f64, height: f64) -> Self {
        Self { width, height }
    }
}

/// A square-cornered slot of `fill`, sized by `size`, holding its children.
#[component]
fn Slot(children: Element, fill: String, size: SlotSize, #[props(default)] testid: String) -> Element {
    let radius = (size.height / 3.0).floor();
    let (width, height) = (size.width, size.height);
    rsx! {
        span {
            class: "slot",
            "data-testid": "{testid}",
            width: "{width}px",
            height: "{height}px",
            border_radius: "{radius}px",
            background: "{fill}",
            {children}
        }
    }
}

/// W or L on its colour; a muted "…" while the round is being played.
#[component]
pub fn ResultBadge(result: Option<GameResult>, #[props(default = 36.0)] size: f64) -> Element {
    let appearance = use_appearance();
    let (text, fill, ink) = match result {
        Some(r) => (result_letter(&appearance, r), result_color(r), "var(--on-accent)"),
        None => ("…".to_owned(), MUTED_FILL, "var(--fg-muted)"),
    };
    rsx! {
        Slot { fill, size: SlotSize::new(size, size), testid: "result-badge",
            span { class: "heavy", style: "font-size: {size * 0.4}px; color: {ink};", "{text}" }
        }
    }
}

/// Went first or second as a 1 / 2 keycap; a muted dash while unknown. `first` and `second` (translated) are what
/// a screen reader says.
#[component]
pub fn TurnBadge(
    went_first: Option<bool>,
    first: String,
    second: String,
    #[props(default = 36.0)] size: f64,
) -> Element {
    let Some(went_first) = went_first else {
        return rsx! {
            Slot { fill: MUTED_FILL, size: SlotSize::new(size + 4.0, size), testid: "turn-badge",
                span { style: "font-size: {size * 0.36}px; color: var(--fg-muted);", "—" }
            }
        };
    };
    let (icon, label) = if went_first {
        (icons::LOOKS_ONE, first)
    } else {
        (icons::LOOKS_TWO, second)
    };
    rsx! {
        Slot { fill: "var(--surface-high)", size: SlotSize::new(size + 4.0, size), testid: "turn-badge",
            span { role: "img", "aria-label": "{label}", IconView { icon, size: size * 0.72, color: "var(--fg)" } }
        }
    }
}

/// A rounded-square die showing `pips` (1 to 6), placed as the share cards place them.
#[component]
pub fn DieFace(pips_shown: u8, color: String, pip_color: String, size: f64) -> Element {
    let diameter = size * f64::from(PIP_DIAMETER);
    let radius = size * f64::from(CORNER_RADIUS);
    rsx! {
        span {
            class: "die-face",
            "data-testid": "die-face-{pips_shown}",
            width: "{size}px",
            height: "{size}px",
            border_radius: "{radius}px",
            background: "{color}",
            for (x, y) in pips(pips_shown).iter().copied() {
                span {
                    class: "pip",
                    width: "{diameter}px",
                    height: "{diameter}px",
                    left: "{f64::from(x) * size - diameter / 2.0}px",
                    top: "{f64::from(y) * size - diameter / 2.0}px",
                    background: "{pip_color}",
                }
            }
        }
    }
}

/// Won the die roll: a green six. Lost: a red one. Unknown: a muted die icon.
#[component]
pub fn DieBadge(won: Option<bool>, #[props(default = 36.0)] size: f64) -> Element {
    let Some(won) = won else {
        return rsx! {
            Slot { fill: MUTED_FILL, size: SlotSize::new(size + 8.0, size), testid: "die-badge",
                IconView { icon: icons::CASINO, size: size * 0.5, color: "var(--fg-muted)" }
            }
        };
    };
    let color = if won { "var(--success)" } else { "var(--error)" };
    let fill = soft_fill(color);
    rsx! {
        Slot { fill, size: SlotSize::new(size + 8.0, size), testid: "die-badge",
            DieFace { pips_shown: if won { WON_PIPS } else { LOST_PIPS }, color, pip_color: "var(--on-accent)", size: size * 0.6 }
        }
    }
}

/// Who chose the turn where no die decided it: `you` in the primary accent, `them` neutral, a muted hand while
/// unknown. Labels come translated.
#[component]
pub fn ChooserBadge(chose: Option<bool>, you: String, them: String, #[props(default = 36.0)] size: f64) -> Element {
    let Some(chose) = chose else {
        return rsx! {
            Slot { fill: MUTED_FILL, size: SlotSize::new(size + 8.0, size), testid: "chooser-badge",
                IconView { icon: icons::FRONT_HAND_OUTLINED, size: size * 0.45, color: "var(--fg-muted)" }
            }
        };
    };
    let (text, ink, fill) = if chose {
        (you, "var(--primary)", "var(--primary-soft)")
    } else {
        (them, "var(--fg)", "var(--surface-high)")
    };
    rsx! {
        Slot { fill, size: SlotSize::new(size + 8.0, size), testid: "chooser-badge",
            span { class: "heavy", style: "font-size: {size * 0.32}px; color: {ink};", "{text}" }
        }
    }
}

/// A best of 3's game score ("2-1"): on the result's colour once decided, muted while it's played.
#[component]
pub fn ScoreBadge(wins: u8, losses: u8, result: Option<GameResult>, #[props(default = 36.0)] size: f64) -> Element {
    let (fill, ink) = match result {
        Some(r) => (result_color(r), "var(--on-accent)"),
        None => (MUTED_FILL, "var(--fg-muted)"),
    };
    rsx! {
        Slot { fill, size: SlotSize::new(size + 6.0, size), testid: "score-badge",
            span { class: "heavy", style: "font-size: {size * 0.36}px; color: {ink};", "{wins}-{losses}" }
        }
    }
}
