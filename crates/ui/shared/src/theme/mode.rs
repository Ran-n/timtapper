/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 11:14:50.568904
+ Revised: 	2026/12/15 11:25:18.998696
*/

//! The mode a person picks in Settings (System, Light, Dark) and the brightness it resolves to: the palette shown is
//! always one of a theme's two.

use super::Brightness;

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
