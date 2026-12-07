/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:45.030777
+ Revised: 	2026/12/05 22:26:56.193474
*/

//! The bundled fonts: Poppins (the Python app's, OFL) in its three weights, and the Material Icons subset
//! `packaging/icons/subset_icons.py` cuts. Declared from Rust because only `asset!` knows where each file is served
//! on each target; `shared.css` uses the families by name.

use dioxus::prelude::*;

const POPPINS_REGULAR: Asset = asset!("/assets/fonts/Poppins-Regular.ttf");
const POPPINS_SEMIBOLD: Asset = asset!("/assets/fonts/Poppins-SemiBold.ttf");
const POPPINS_EXTRABOLD: Asset = asset!("/assets/fonts/Poppins-ExtraBold.ttf");
const MATERIAL_ICONS: Asset = asset!("/assets/fonts/material-icons.woff2");

/// The `@font-face` rules for every bundled font.
#[must_use]
pub fn font_faces() -> String {
    let poppins = [
        (400, POPPINS_REGULAR),
        (600, POPPINS_SEMIBOLD),
        (800, POPPINS_EXTRABOLD),
    ]
    .iter()
    .map(|(weight, src)| {
        format!(
            "@font-face {{ font-family: \"Poppins\"; font-weight: {weight}; font-display: swap; src: url(\"{src}\"); }}"
        )
    })
    .collect::<Vec<_>>()
    .join(" ");
    format!(
        "{poppins} @font-face {{ font-family: \"Material Icons\"; font-display: block; src: url(\"{MATERIAL_ICONS}\") format(\"woff2\"); }}"
    )
}
