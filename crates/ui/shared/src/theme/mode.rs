/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 11:14:50.568904
+ Revised: 	2026/12/15 20:14:29.911150
*/

//! The mode a person picks in Settings (System, Light, Dark): the palette shown is always one of a theme's two.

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
}
