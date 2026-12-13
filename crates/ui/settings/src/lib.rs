/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:44.485142
+ Revised: 	2026/12/13 20:42:42.260692
*/

//! The Settings tab (`ui/settings_view.py`): language, theme and mode; the leader catalogue update; backup export
//! and import; Updates (the in-app updater's section); About; Thanks. Each section is its own component,
//! reading the shared [`timtapper_ui_shared::Services`] and posting notices; none changes another.

mod about;
mod backup;
mod leaders;
mod licence_text;
mod look;
mod thanks;
mod updates;

use dioxus::prelude::*;

pub use about::{BREREN_LOGO_ORIGINAL, build_line};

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
        thanks::Thanks {}
    }
}
