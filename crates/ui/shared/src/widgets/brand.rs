/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:46.253760
+ Revised: 	2026/12/21 00:58:35.706710
*/

//! The app's own pictures: its mark and each language's flag (the Python app's (1.5.0) `ui/widgets.py`'s `logo` and
//! `flag`). The image files are bundled with this crate, so every screen that shows them gets them on every target.
//! The mark is the Champion drawn in place (`assets/champion.svg`, from `packaging/icons/draw_logo.py`), so a tap on
//! him plays his cheer: a squat, a jump with both arms waving and his legs kicking out, the crown wobbling as he lands.

use dioxus::prelude::*;
use timtapper_i18n::Lang;

use crate::use_appearance;

/// The Champion with no background, each part that moves in a class of its own (`jump`, `arm-l`, `arm-r`, `leg-l`,
/// `leg-r`, `crown`, `mouth`; the steps are in `shared.css`).
const CHAMPION: &str = include_str!("../../assets/champion.svg");
const FLAG_GB: Asset = asset!("/assets/flags/gb.svg");
const FLAG_ES: Asset = asset!("/assets/flags/es.svg");
const FLAG_GL: Asset = asset!("/assets/flags/gl.svg");

/// The app's logo (a crowned card), a button: a tap plays his cheer, again from the start on each tap; a double tap also
/// runs `on_double_tap` where one is given (About opens him full screen). `cheering` plays the cheer as he appears.
#[component]
pub fn Logo(
    #[props(default = 32.0)] size: f64,
    #[props(default)] on_double_tap: Option<Callback<()>>,
    #[props(default)] cheering: bool,
) -> Element {
    let appearance = use_appearance();
    let mut cheers = use_signal(|| u32::from(cheering));
    let class = cheer_class(cheers());
    rsx! {
        button {
            class: "logo",
            style: "width: {size}px; height: {size}px;",
            "aria-label": appearance.tr("Make the champion cheer"),
            "data-testid": "logo",
            "data-cheers": "{cheers}",
            onclick: move |e| {
                // a tap on him in an overlay is for him, not a tap outside to close it
                e.stop_propagation();
                cheers += 1;
            },
            ondoubleclick: move |e| {
                e.stop_propagation();
                if let Some(open) = on_double_tap {
                    open.call(());
                }
            },
            span { class: "{class}", dangerous_inner_html: CHAMPION }
        }
    }
}

/// The class that plays the cheer for the `cheers`-th time: none before the first, then two names in turn, whose
/// animations are named apart, so each tap starts the cheer again even while one plays.
#[must_use]
pub fn cheer_class(cheers: u32) -> &'static str {
    match cheers {
        0 => "champion",
        n if n % 2 == 1 => "champion cheer-a",
        _ => "champion cheer-b",
    }
}

/// The flag beside a language: the country's where it has one, Galicia's for Galician. SVG, as Windows draws no
/// flag emoji.
#[must_use]
pub fn flag_src(lang: Lang) -> Asset {
    match lang {
        Lang::En => FLAG_GB,
        Lang::Es => FLAG_ES,
        Lang::Gl => FLAG_GL,
    }
}

/// A language's flag as a small 3:2 rounded chip with a hairline edge (white flags need one).
#[component]
pub fn Flag(lang: Lang, #[props(default = 18.0)] height: f64) -> Element {
    let width = height * 1.5;
    rsx! { img { class: "flag", src: flag_src(lang), width: "{width}", height: "{height}", alt: "" } }
}
