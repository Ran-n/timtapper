/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:46.076089
+ Revised: 	2026/12/27 14:04:05.682637
*/

//! Themes and the colour vocabulary every screen shares, as the Python app's (1.5.0) `ui/theme.py`: a theme is a named
//! pair of hand-picked palettes (light and dark), and the mode (System, Light, Dark) picks which one shows. The palette
//! reaches the page as CSS variables, so switching theme or mode restyles every screen without rebuilding it; System
//! leaves the choice to the platform's `prefers-color-scheme`, or to the page root's `data-system` where the platform
//! sets it.

use timtapper_i18n::Translate;

use crate::{color::mix, legible::MIN_TEXT_CONTRAST, palettes::THEMES};

mod mode;
pub use mode::Mode;

/// The theme a new install starts with.
pub const DEFAULT_THEME: &str = "gruvbox";

/// One palette: a theme in one brightness. Accents double as text on `bg` and as fills under the page's `--on-accent`
/// ink (`Inks::on_accent`, the one that reads on them), which is what the page renders.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scheme {
    /// Whether this is the dark palette.
    pub dark: bool,
    /// The page background.
    pub bg: &'static str,
    /// Cards.
    pub surface: &'static str,
    /// Raised elements, chips, empty badges.
    pub surface_high: &'static str,
    /// Inputs, the strongest container.
    pub surface_highest: &'static str,
    /// Main text.
    pub fg: &'static str,
    /// Secondary text.
    pub fg_muted: &'static str,
    /// Borders.
    pub outline: &'static str,
    /// The main accent.
    pub primary: &'static str,
    /// The second accent.
    pub secondary: &'static str,
    /// The third accent (top cut, the bye's frame).
    pub tertiary: &'static str,
    /// Losses and errors.
    pub error: &'static str,
    /// Wins.
    pub success: &'static str,
}

impl Scheme {
    /// A soft fill of `color` that sits on a card: `amount` of it over the surface.
    #[must_use]
    pub fn tint(&self, color: &str, amount: f64) -> String {
        mix(color, self.surface, amount)
    }

    /// Hairline borders.
    #[must_use]
    pub fn outline_variant(&self) -> String {
        mix(self.outline, self.surface, 0.45)
    }

    /// The palette as CSS custom properties, one `--name: value;` each; text colours made legible
    /// ([`Scheme::inks`]), and the soft fills made from them.
    #[must_use]
    pub fn css_vars(&self) -> String {
        let scheme = if self.dark { "dark" } else { "light" };
        let vars = self
            .variables()
            .iter()
            .map(|(name, value)| format!("--{name}: {value};"))
            .collect::<Vec<_>>()
            .join(" ");
        format!("color-scheme: {scheme}; {vars}")
    }

    /// Each CSS variable's name and value: the page's colours, the text colours made legible and the soft fills made
    /// from them.
    fn variables(&self) -> Vec<(&'static str, String)> {
        let inks = self.inks();
        vec![
            ("bg", self.bg.to_owned()),
            ("surface", self.surface.to_owned()),
            ("surface-low", mix(self.surface, self.bg, 0.5)),
            ("surface-high", self.surface_high.to_owned()),
            ("surface-highest", self.surface_highest.to_owned()),
            ("fg", self.fg.to_owned()),
            ("fg-raised", inks.fg_raised.clone()),
            ("fg-muted", inks.fg_muted.clone()),
            ("outline", self.outline.to_owned()),
            ("outline-variant", self.outline_variant()),
            // a switch's off track and knob: 3:1 on every surface it sits on (`Scheme::boundary`)
            ("switch-off", self.boundary()),
            ("primary", inks.primary.clone()),
            (
                "primary-container",
                self.container(&inks.primary, 0.28, MIN_TEXT_CONTRAST),
            ),
            ("primary-soft", self.tint(&inks.primary, 0.22)),
            // it holds the selected tab's icon, a graphic: 3:1
            ("nav-indicator", self.container(&inks.primary, 0.35, 3.0)),
            ("secondary", inks.secondary.clone()),
            ("tertiary", inks.tertiary.clone()),
            ("error", inks.error.clone()),
            ("error-soft", self.tint(&inks.error, 0.22)),
            ("success", inks.success.clone()),
            ("success-soft", self.tint(&inks.success, 0.22)),
            // the pills' and badges' tints for the other colours they are drawn in (`widgets::soft_fill`): an old
            // WebView has no colour-mix to make them in the page
            ("secondary-soft", self.tint(&inks.secondary, 0.22)),
            ("tertiary-soft", self.tint(&inks.tertiary, 0.22)),
            ("fg-muted-soft", self.tint(&inks.fg_muted, 0.22)),
            ("on-accent", inks.on_accent),
        ]
    }
}

/// How a theme is named: its own proper name (Gruvbox, Nord…) in every language, or a generic word that is
/// translated ("Classic").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeName {
    /// Shown as is.
    Proper(&'static str),
    /// Looked up in the reader's language.
    Translated(&'static str),
}

/// Which palette of a theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Brightness {
    /// The light palette.
    Light,
    /// The dark palette.
    Dark,
}

/// A theme: its stored key, its name and its two palettes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppTheme {
    /// The stored key, e.g. `"gruvbox"`.
    pub key: &'static str,
    /// Its name.
    pub name: ThemeName,
    /// The light palette.
    pub light: Scheme,
    /// The dark palette.
    pub dark: Scheme,
}

impl AppTheme {
    /// The theme's name in the reader's language (proper names stay as they are).
    #[must_use]
    pub fn label(&self, tr: Translate<'_>) -> String {
        match self.name {
            ThemeName::Proper(name) => name.to_owned(),
            ThemeName::Translated(word) => tr(word),
        }
    }

    /// The palette for `brightness`.
    #[must_use]
    pub fn scheme(&self, brightness: Brightness) -> &Scheme {
        match brightness {
            Brightness::Light => &self.light,
            Brightness::Dark => &self.dark,
        }
    }

    /// The page's style for this theme in `mode`: one palette, or both with the platform choosing (System).
    #[must_use]
    pub fn css(&self, mode: Mode) -> String {
        match mode {
            Mode::Light => format!(":root {{ {} }}", self.light.css_vars()),
            Mode::Dark => format!(":root {{ {} }}", self.dark.css_vars()),
            // the platform's `prefers-color-scheme`, unless the page root says the system's brightness itself
            // (`data-system`: Android's WebView follows the app's light theme, not the phone's dark mode)
            Mode::System => {
                let (light, dark) = (self.light.css_vars(), self.dark.css_vars());
                format!(
                    ":root {{ {light} }} @media (prefers-color-scheme: dark) {{ :root {{ {dark} }} }}                      :root[data-system=light] {{ {light} }} :root[data-system=dark] {{ {dark} }}"
                )
            }
        }
    }
}

/// The theme stored under `key`; the default for none or a theme that no longer exists.
#[must_use]
pub fn get_theme(key: Option<&str>) -> &'static AppTheme {
    let default = THEMES.iter().find(|t| t.key == DEFAULT_THEME).unwrap_or(&THEMES[0]);
    key.and_then(|k| THEMES.iter().find(|t| t.key == k)).unwrap_or(default)
}

/// Every theme.
#[must_use]
pub fn themes() -> &'static [AppTheme] {
    &THEMES
}
