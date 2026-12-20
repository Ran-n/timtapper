/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:46.373087
+ Revised: 	2026/12/20 12:27:08.463361
*/

//! Soft-tinted labels (the Python app's (1.5.0) `ui/widgets.py`): the plain pill, the event type in its tier's colour
//! with its icon, and a record's win-loss and win-rate pills.

use dioxus::prelude::*;
use timtapper_events::Record;
use timtapper_i18n::event_type_label;
use timtapper_stats::percent;

use crate::{IconView, icons, icons::Icon, use_appearance};

/// The stroke a pill's text is set in.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Weight {
    /// The body weight.
    #[default]
    Regular,
    /// The heavy weight of an event type's label.
    Heavy,
}

/// How a pill is drawn: the icon that leads it, its text size and its weight.
#[derive(Clone, PartialEq)]
pub struct PillLook {
    /// The icon before the text, if any.
    pub icon: Option<Icon>,
    /// The text size in pixels (the icon is 2 pixels larger).
    pub size: f64,
    /// The text's weight.
    pub weight: Weight,
}

impl Default for PillLook {
    fn default() -> Self {
        Self {
            icon: None,
            size: 13.0,
            weight: Weight::Regular,
        }
    }
}

/// A rounded label in `color` on a soft tint of it, drawn as `look` says.
#[component]
pub fn Pill(
    text: String,
    color: String,
    #[props(default)] look: PillLook,
    #[props(default)] testid: String,
) -> Element {
    let weight = match look.weight {
        Weight::Regular => "",
        Weight::Heavy => " heavy",
    };
    let fill = soft_fill(&color);
    let size = look.size;
    rsx! {
        span {
            class: "pill{weight}",
            "data-testid": "{testid}",
            color: "{color}",
            background: "{fill}",
            font_size: "{size}px",
            if let Some(icon) = look.icon {
                IconView { icon, size: size + 2.0, color: "{color}" }
            }
            "{text}"
        }
    }
}

/// The colour variables a pill or badge is drawn in, each with its soft tint (`--<name>-soft`, made by `theme.rs`).
const TINTED: [&str; 6] = ["primary", "secondary", "tertiary", "success", "error", "fg-muted"];

/// The soft fill under a colour variable: its tint from the theme, 22 % of the colour over the card. Only the
/// variables in [`TINTED`] have one; any other reads as the muted tint.
#[must_use]
pub fn soft_fill(color: &str) -> String {
    let name = color
        .strip_prefix("var(--")
        .and_then(|rest| rest.strip_suffix(')'))
        .filter(|name| TINTED.contains(name))
        .unwrap_or("fg-muted");
    format!("var(--{name}-soft)")
}

/// The icon of each event type; with the tier colour, what tells types apart.
#[must_use]
pub fn event_type_icon(key: &str) -> Icon {
    match key {
        "testing" => icons::SCIENCE_OUTLINED,
        "pirates_party" => icons::CELEBRATION_OUTLINED,
        "locals" => icons::STOREFRONT_OUTLINED,
        "release" => icons::NEW_RELEASES_OUTLINED,
        "sealed" => icons::INVENTORY_2_OUTLINED,
        "heroines_battle" => icons::FACE_3_OUTLINED,
        "team" => icons::GROUPS_OUTLINED,
        "store_championship" => icons::WORKSPACE_PREMIUM_OUTLINED,
        // one cup at two tiers: the same diamond, told apart by the name and the tier's colour
        "store_treasure_cup" | "treasure_cup" => icons::DIAMOND_OUTLINED,
        "flagship" => icons::SAILING_OUTLINED,
        "extra_battle" => icons::BOLT_OUTLINED,
        "regional" => icons::MAP_OUTLINED,
        "national" => icons::FLAG_OUTLINED,
        "worlds" => icons::PUBLIC,
        _ => icons::EVENT_OUTLINED,
    }
}

/// The accent an event type is drawn in, by tier: the championship ladder, premier store events, store events and
/// casual play, in the theme's own accents so every theme reads them. An unknown type reads as casual.
#[must_use]
pub fn tier_color(key: &str) -> &'static str {
    match key {
        "regional" | "national" | "worlds" => "var(--primary)",
        "treasure_cup" | "flagship" | "extra_battle" => "var(--tertiary)",
        "store_championship" | "store_treasure_cup" | "locals" | "heroines_battle" => "var(--secondary)",
        _ => "var(--fg-muted)",
    }
}

/// The event type as icon and translated label in its tier's colour.
#[component]
pub fn EventTypePill(type_key: String) -> Element {
    let appearance = use_appearance();
    let label = appearance.with_tr(|tr| event_type_label(tr, &type_key));
    rsx! {
        Pill {
            text: label,
            color: tier_color(&type_key),
            look: PillLook { icon: Some(event_type_icon(&type_key)), size: 12.0, weight: Weight::Heavy },
            testid: "event-type",
        }
    }
}

/// Green at a 50 % win rate or more, red below, muted with no games.
#[must_use]
pub fn rate_color(record: Record) -> &'static str {
    match record.win_rate() {
        None => "var(--fg-muted)",
        Some(rate) if rate >= 0.5 => "var(--success)",
        Some(_) => "var(--error)",
    }
}

/// A neutral win-loss pill beside a win-rate pill in [`rate_color`]; one muted dash with no games.
#[component]
pub fn RecordBadges(record: Record, #[props(default = 13.0)] size: f64) -> Element {
    if record.games() == 0 {
        return rsx! { Pill { text: "—", color: "var(--fg-muted)", look: PillLook { size, ..PillLook::default() }, testid: "record-badge" } };
    }
    let look = PillLook {
        size,
        ..PillLook::default()
    };
    rsx! {
        span { class: "badges",
            Pill { text: record.label(), color: "var(--fg-muted)", look: look.clone(), testid: "record-badge" }
            Pill { text: percent(record.win_rate()), color: rate_color(record), look, testid: "rate-badge" }
        }
    }
}
