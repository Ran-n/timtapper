/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/13 08:39:02.988146
+ Revised: 	2026/12/13 08:42:33.867622
*/

//! The colour the desktop window's webview paints before the page's first frame: the background of the theme and
//! mode the app opens in. WebView2 paints white until then, so a dark theme started with half a second of white.

use timtapper_ui_shared::{AppTheme, Appearance, Mode};

use crate::settings::AppSettings;

/// The opening screen's background, as RGBA.
pub fn background() -> (u8, u8, u8, u8) {
    let (_, theme, mode) = Appearance::remembered(&AppSettings::open(), None);
    rgba(background_of(theme, mode, system_dark))
}

/// `theme`'s background in `mode`; `system_dark` answers for [`Mode::System`].
fn background_of(theme: &AppTheme, mode: Mode, system_dark: fn() -> bool) -> &'static str {
    let dark = match mode {
        Mode::Light => false,
        Mode::Dark => true,
        Mode::System => system_dark(),
    };
    if dark { theme.dark.bg } else { theme.light.bg }
}

/// `#rrggbb` as opaque RGBA; a channel that doesn't parse reads as white's.
fn rgba(hex: &str) -> (u8, u8, u8, u8) {
    let channel = |at: usize| {
        hex.get(at..at + 2)
            .and_then(|two| u8::from_str_radix(two, 16).ok())
            .unwrap_or(u8::MAX)
    };
    (channel(1), channel(3), channel(5), u8::MAX)
}

/// Whether Windows gives apps its dark mode, which the webview's `prefers-color-scheme` follows; light when the
/// setting can't be read (Windows before 10 1809 has none).
#[cfg(windows)]
fn system_dark() -> bool {
    windows_registry::CURRENT_USER
        .open(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize")
        .and_then(|key| key.get_u32("AppsUseLightTheme"))
        .is_ok_and(|light| light == 0)
}

/// Other desktops: light, as the webview starts.
#[cfg(not(windows))]
fn system_dark() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use timtapper_ui_shared::get_theme;

    use super::*;

    #[test]
    fn the_colour_is_the_opening_themes_background_in_its_mode() {
        let gruvbox = get_theme(Some("gruvbox"));
        assert_eq!(background_of(gruvbox, Mode::Dark, || false), gruvbox.dark.bg);
        assert_eq!(background_of(gruvbox, Mode::Light, || true), gruvbox.light.bg);
        assert_eq!(background_of(gruvbox, Mode::System, || true), gruvbox.dark.bg);
        assert_eq!(background_of(gruvbox, Mode::System, || false), gruvbox.light.bg);
    }

    #[test]
    fn a_hex_colour_reads_as_opaque_rgba() {
        assert_eq!(rgba("#282828"), (0x28, 0x28, 0x28, 255));
        assert_eq!(rgba("#fbf1c7"), (0xfb, 0xf1, 0xc7, 255));
        assert_eq!(rgba("#zz"), (255, 255, 255, 255));
    }

    #[cfg(windows)]
    #[test]
    fn windows_dark_mode_is_read_without_failing() {
        let _ = system_dark(); // either answer is right: it depends on the machine
    }
}
