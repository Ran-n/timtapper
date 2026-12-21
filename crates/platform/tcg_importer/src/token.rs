/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 15:07:09.793858
+ Revised: 	2026/12/21 15:24:53.805527
*/

//! The sign-in token the importer calls TCG+ with, kept by the app (the platform's secret store). The importer only
//! reads it at the start and writes the one a refresh gives.

use timtapper_tcg_plus::{TcgPlus, TcgPlusError};

use crate::error::ImportError;

/// Where the TCG+ session token is kept.
pub trait TokenVault {
    /// The saved token; `None` when the person isn't signed in.
    fn load(&self) -> Option<String>;
    /// Keeps `token` in place of the one saved.
    ///
    /// # Errors
    /// The secret store refused it; the text says why (for the log).
    fn save(&self, token: &str) -> Result<(), String>;
}

/// A client for the saved sign-in, at `base` (TCG+'s API address) through `proxy` when given.
///
/// # Errors
/// [`TcgPlusError::SignedOut`] when no token is saved; [`TcgPlusError::Network`] for an address or proxy the client
/// refuses.
pub fn connect(vault: &dyn TokenVault, base: &str, proxy: Option<&str>) -> Result<TcgPlus, ImportError> {
    let token = vault.load().ok_or(TcgPlusError::SignedOut)?;
    Ok(TcgPlus::new(base, &token, proxy)?)
}
