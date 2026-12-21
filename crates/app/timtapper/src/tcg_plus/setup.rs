/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:42:13.492067
+ Revised: 	2026/12/21 16:42:13.492067
*/

//! What the owner calls and what it keeps its sign-in in: TCG+'s address, the pause between calls and the secret store.
//! A release build has TCG+ and the platform's store. A driven build (feature `test-driver`) has none of them: its
//! calls go to the address its data folder names in `tcg_plus_driven.txt` (`base=…`, a local fake server; this machine's
//! closed port 1 when absent), with no pause, and its sign-in is the fake one the test set in `tcg_plus_vault.txt`.

use std::time::Duration;

#[cfg(not(feature = "test-driver"))]
use timtapper_tcg_plus::{API_BASE, DEFAULT_PAUSE};

use super::vault::Vault;

/// Everything the owner's client needs from the build: the address, the pause and the secret store.
pub struct Wiring {
    /// The address the client calls, read each time a client is made (a driven build's test may name it after start).
    pub base: Box<dyn Fn() -> String>,
    /// The pause between two calls.
    pub pause: Duration,
    /// The sign-in's secret store.
    pub vault: Vault,
}

/// The wiring of this build: TCG+ and the platform's store, or a driven build's fake ones.
#[cfg(not(feature = "test-driver"))]
#[must_use]
pub fn wiring() -> Wiring {
    Wiring {
        base: Box::new(|| API_BASE.to_owned()),
        pause: DEFAULT_PAUSE,
        vault: Vault::system(),
    }
}

/// The wiring of a driven build (see the module's docs).
#[cfg(feature = "test-driver")]
#[must_use]
pub fn wiring() -> Wiring {
    Wiring {
        base: Box::new(driven::base),
        pause: Duration::ZERO,
        vault: Vault::system(),
    }
}

/// The token a driven build's sign-in saves in place of TCG+'s window.
#[cfg(feature = "test-driver")]
pub const FAKE_TOKEN: &str = "driven-sign-in-token";

/// The address a driven build calls when its data folder names none: this machine's port 1, closed.
#[cfg(feature = "test-driver")]
pub const CLOSED_BASE: &str = "http://127.0.0.1:1";

#[cfg(feature = "test-driver")]
mod driven {
    use super::CLOSED_BASE;

    /// The config file of a driven build, in its data folder.
    const CONFIG: &str = "tcg_plus_driven.txt";

    /// The `base=` line of the config, read when a client is made (a test may change it before a sign-in).
    pub fn base() -> String {
        let text = timtapper_paths::data_dir()
            .ok()
            .and_then(|dir| std::fs::read_to_string(dir.path().join(CONFIG)).ok());
        let base = text
            .as_deref()
            .and_then(|text| text.lines().find_map(|line| line.strip_prefix("base=")))
            .map_or_else(|| CLOSED_BASE.to_owned(), |base| base.trim().to_owned());
        tracing::info!(target: "timtapper::tcg_plus", base = %base, "driven build: TCG+ is at this address, no other is asked");
        base
    }
}
