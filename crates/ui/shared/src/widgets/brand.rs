/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:46.253760
+ Revised: 	2026/12/20 00:33:27.356765
*/

//! The app's own pictures: its mark and each language's flag (the Python app's (1.5.0) `ui/widgets.py`'s `logo` and
//! `flag`). The image files are bundled with this crate, so every screen that shows them gets them on every target.

use dioxus::prelude::*;
use timtapper_i18n::Lang;

const LOGO_MARK: Asset = asset!("/assets/logo_mark.png");
const FLAG_GB: Asset = asset!("/assets/flags/gb.svg");
const FLAG_ES: Asset = asset!("/assets/flags/es.svg");
const FLAG_GL: Asset = asset!("/assets/flags/gl.svg");

/// The app's logo (a crowned card), square with round corners, as `packaging/icons/draw_logo.py` draws it.
#[component]
pub fn Logo(#[props(default = 32.0)] size: f64) -> Element {
    rsx! { img { class: "logo", src: LOGO_MARK, width: "{size}", height: "{size}", alt: "", "data-testid": "logo" } }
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
