/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 01:38:07.826517
+ Revised: 	2026/12/24 10:49:10.023726
*/

//! Which release build this is, and the name of every release file: one function builds them all
//! ([`Asset::file_name`]), the app and CI alike (through the `timtapper-asset-name` bin), so names can't drift.

use std::fmt;

/// The version this copy runs: the workspace's, or the `TIMTAPPER_TEST_VERSION` a debug build was compiled with (the
/// end-to-end update test builds a 0.0.1 and a 0.0.2, `packaging/tests/test_self_update.py`). Release builds ignore
/// it, like every other test override (`docs/development.md`, "Releases (Rust)").
pub const VERSION: &str = match option_env!("TIMTAPPER_TEST_VERSION") {
    Some(version) if cfg!(debug_assertions) => version,
    _ => env!("CARGO_PKG_VERSION"),
};

/// An Android ABI with its own APK.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Abi {
    /// 64-bit ARM: nearly every phone.
    Arm64,
    /// 32-bit ARM.
    Armv7,
    /// x86-64: emulators and a few tablets.
    X86_64,
}

impl Abi {
    /// Every ABI, as the release lists them.
    pub const ALL: [Self; 3] = [Self::Arm64, Self::Armv7, Self::X86_64];

    /// Android's name for it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Arm64 => "arm64-v8a",
            Self::Armv7 => "armeabi-v7a",
            Self::X86_64 => "x86_64",
        }
    }
}

/// A platform a release build is made for (`TIMTAPPER_RELEASE_TARGET`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    /// Windows on x86-64.
    Windows,
    /// Android on one ABI.
    Android(Abi),
    /// The bundle for Google Play, on every ABI: Google Play updates it, and forbids an app to update itself.
    AndroidPlay,
    /// The web build.
    Web,
}

impl Target {
    /// Every release target.
    pub const ALL: [Self; 6] = [
        Self::Windows,
        Self::Android(Abi::Arm64),
        Self::Android(Abi::Armv7),
        Self::Android(Abi::X86_64),
        Self::AndroidPlay,
        Self::Web,
    ];

    /// The target named `text` (`windows-x86_64`, `android-arm64-v8a`, ..., `web`).
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.to_string() == text)
    }

    /// The file a copy on this target updates itself from: the portable exe on Windows (an installed copy runs the
    /// same binary), its ABI's APK on Android, none for a copy something else updates: Google Play's, and the web's (its
    /// service worker does).
    #[must_use]
    pub const fn update_asset(self) -> Option<Asset> {
        match self {
            Self::Windows => Some(Asset::WindowsPortable),
            Self::Android(abi) => Some(Asset::AndroidApk(abi)),
            Self::AndroidPlay | Self::Web => None,
        }
    }
}

impl fmt::Display for Target {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Windows => f.write_str("windows-x86_64"),
            Self::Android(abi) => write!(f, "android-{}", abi.name()),
            Self::AndroidPlay => f.write_str("android-aab"),
            Self::Web => f.write_str("web"),
        }
    }
}

/// A file every release carries (each also with its `.b3` and `.minisig`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Asset {
    /// The Windows program, one file that installs nothing.
    WindowsPortable,
    /// The per-user Windows installer.
    WindowsSetup,
    /// One ABI's APK.
    AndroidApk(Abi),
    /// The APK with every ABI.
    AndroidUniversal,
    /// The bundle for Google Play.
    AndroidBundle,
    /// The web site.
    WebSite,
}

impl Asset {
    /// Every release file, in the order a release lists them.
    pub const ALL: [Self; 8] = [
        Self::WindowsPortable,
        Self::WindowsSetup,
        Self::AndroidApk(Abi::Arm64),
        Self::AndroidApk(Abi::Armv7),
        Self::AndroidApk(Abi::X86_64),
        Self::AndroidUniversal,
        Self::AndroidBundle,
        Self::WebSite,
    ];

    /// The key CI names it by (`timtapper-asset-name <key>`).
    #[must_use]
    pub fn key(self) -> String {
        match self {
            Self::WindowsPortable => "windows-x86_64-portable".into(),
            Self::WindowsSetup => "windows-x86_64-setup".into(),
            Self::AndroidApk(abi) => format!("android-{}", abi.name()),
            Self::AndroidUniversal => "android-universal".into(),
            Self::AndroidBundle => "android-bundle".into(),
            Self::WebSite => "web".into(),
        }
    }

    /// The asset with key `text`.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|a| a.key() == text)
    }

    /// Its file name in the release of `version`.
    #[must_use]
    pub fn file_name(self, version: &str) -> String {
        match self {
            Self::WindowsPortable => format!("timtapper-{version}-windows-x86_64-portable.exe"),
            Self::WindowsSetup => format!("timtapper-{version}-windows-x86_64-setup.exe"),
            Self::AndroidApk(abi) => format!("timtapper-{version}-{}.apk", abi.name()),
            Self::AndroidUniversal => format!("timtapper-{version}-universal.apk"),
            Self::AndroidBundle => format!("timtapper-{version}.aab"),
            Self::WebSite => format!("timtapper-{version}-web.zip"),
        }
    }
}

/// The release target compiled in (`TIMTAPPER_RELEASE_TARGET` at build time), or `None` for a build from source,
/// which never offers updates. A debug build reads the variable at run time too, so tests can act as a release.
#[must_use]
pub fn release_target() -> Option<Target> {
    #[cfg(debug_assertions)]
    if let Ok(name) = std::env::var("TIMTAPPER_RELEASE_TARGET") {
        return parse_logged(&name);
    }
    option_env!("TIMTAPPER_RELEASE_TARGET").and_then(parse_logged)
}

fn parse_logged(name: &str) -> Option<Target> {
    let target = Target::parse(name);
    if target.is_none() {
        tracing::warn!(target: "timtapper::update", name, "unknown release target: treated as a build from source");
    }
    target
}
