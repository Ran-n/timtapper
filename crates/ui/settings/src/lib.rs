/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:44.485142
+ Revised: 	2026/12/15 15:01:55.084465
*/

//! The Settings tab (the Python app's (1.5.0) `ui/settings_view.py`): language, theme and mode; the leader catalogue
//! update; backup export and import; Updates (the in-app updater's section); About, whose Credits link opens
//! [`CreditsPage`]. Each section is its own component, reading the shared [`timtapper_ui_shared::Services`] and posting
//! notices; none changes another.

mod about;
mod backup;
mod credits;
mod leaders;
mod licence_text;
mod look;
mod updates;

use dioxus::prelude::*;

pub use about::{BREREN_LOGO_ORIGINAL, build_line};
pub use credits::{CREDITS_PATH, Credits, CreditsPage};

/// Settings' stylesheet; the shell loads it up front, so the tab never shows unstyled.
pub const SETTINGS_CSS: Asset = asset!("/assets/settings.css");

/// The Settings tab's body.
#[component]
pub fn SettingsTab() -> Element {
    rsx! {
        document::Stylesheet { href: SETTINGS_CSS }
        look::Look {}
        leaders::Leaders {}
        backup::Backup {}
        updates::Updates {}
        about::About {}
    }
}
