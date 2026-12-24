/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/07 23:18:40.284698
+ Revised: 	2026/12/24 10:49:10.191417
*/

//! What the app knows about itself, for Settings › About: the version this copy runs and which build it is. The app
//! provides it (its version constant and `TIMTAPPER_RELEASE_TARGET`), so no screen reads the build environment.

use dioxus::prelude::*;

/// Which build this copy is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Build {
    /// A release built for a target, named as the release assets name it (`windows-x86_64`, `android-arm64-v8a`,
    /// `web`).
    Release(String),
    /// Built from source: no release target.
    Source,
}

impl Build {
    /// The build named by a release target, or [`Build::Source`] when there is none.
    #[must_use]
    pub fn from_target(target: Option<String>) -> Self {
        target.filter(|t| !t.is_empty()).map_or(Self::Source, Self::Release)
    }

    /// The target as a person reads it: `Windows x86_64`, `Android arm64-v8a`, `Google Play` (its bundle), `Web`;
    /// `None` from source.
    #[must_use]
    pub fn platform(&self) -> Option<String> {
        let Self::Release(target) = self else {
            return None;
        };
        if target == "android-aab" {
            return Some("Google Play".to_owned());
        }
        let (system, rest) = target.split_once('-').unwrap_or((target, ""));
        let system = match system {
            "windows" => "Windows",
            "android" => "Android",
            "web" => "Web",
            other => other,
        };
        Some(if rest.is_empty() {
            system.to_owned()
        } else {
            format!("{system} {rest}")
        })
    }
}

/// The app's version and build.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppFacts {
    /// The version this copy runs.
    pub version: &'static str,
    /// Which build it is.
    pub build: Build,
}

/// The app's [`AppFacts`].
///
/// # Panics
/// Outside the shell, which provides them.
#[must_use]
pub fn use_app_facts() -> AppFacts {
    use_context()
}
