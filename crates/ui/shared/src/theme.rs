/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:46.076089
+ Revised: 	2026/12/06 17:17:19.369154
*/

//! Themes and the colour vocabulary every screen shares, as `ui/theme.py`: a theme is a named pair of hand-picked
//! palettes (light and dark), and the mode (System, Light, Dark) picks which one shows. The palette reaches the
//! page as CSS variables, so switching theme or mode restyles every screen without rebuilding it; System leaves the
//! choice to the platform's `prefers-color-scheme`, or to the page root's `data-system` where the platform sets it.

use timtapper_i18n::Translate;

use crate::{color::mix, legible::MIN_TEXT_CONTRAST, palettes::THEMES};

/// The theme a new install starts with.
pub const DEFAULT_THEME: &str = "gruvbox";

/// One palette: a theme in one brightness. Accents double as text on `bg` and as fills under `bg`-coloured text.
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
    /// Text and icons drawn on an accent fill.
    #[must_use]
    pub fn on_accent(&self) -> &'static str {
        self.bg
    }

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
        let inks = self.inks();
        let tint = |color: &str, amount: f64| mix(color, self.surface, amount);
        let pairs = [
            ("bg", self.bg.to_owned()),
            ("surface", self.surface.to_owned()),
            ("surface-low", mix(self.surface, self.bg, 0.5)),
            ("surface-high", self.surface_high.to_owned()),
            ("surface-highest", self.surface_highest.to_owned()),
            ("fg", self.fg.to_owned()),
            ("fg-muted", inks.fg_muted.clone()),
            ("outline", self.outline.to_owned()),
            ("outline-variant", self.outline_variant()),
            ("primary", inks.primary.clone()),
            (
                "primary-container",
                self.container(&inks.primary, 0.28, MIN_TEXT_CONTRAST),
            ),
            ("primary-soft", tint(&inks.primary, 0.22)),
            // it holds the selected tab's icon, a graphic: 3:1
            ("nav-indicator", self.container(&inks.primary, 0.35, 3.0)),
            ("secondary", inks.secondary.clone()),
            ("tertiary", inks.tertiary.clone()),
            ("error", inks.error.clone()),
            ("error-soft", tint(&inks.error, 0.22)),
            ("success", inks.success.clone()),
            ("success-soft", tint(&inks.success, 0.22)),
            ("on-accent", inks.on_accent),
        ];
        let scheme = if self.dark { "dark" } else { "light" };
        let vars = pairs
            .iter()
            .map(|(name, value)| format!("--{name}: {value};"))
            .collect::<Vec<_>>()
            .join(" ");
        format!("color-scheme: {scheme}; {vars}")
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

/// Which palette shows: the platform's choice, or always light or dark.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    /// Follow the system (the browser on the web).
    #[default]
    System,
    /// Always the light palette.
    Light,
    /// Always the dark palette.
    Dark,
}

impl Mode {
    /// Every mode, in the order Settings shows them.
    pub const ALL: [Self; 3] = [Self::System, Self::Light, Self::Dark];

    /// The stored key.
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    /// The mode a stored key names; System for any other (a value from an older release reads as the default).
    #[must_use]
    pub fn from_key(key: Option<&str>) -> Self {
        Self::ALL.into_iter().find(|m| Some(m.key()) == key).unwrap_or_default()
    }

    /// The palette on screen in this mode when the system is in `system`.
    #[must_use]
    pub fn brightness(self, system: Brightness) -> Brightness {
        match self {
            Self::System => system,
            Self::Light => Brightness::Light,
            Self::Dark => Brightness::Dark,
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
