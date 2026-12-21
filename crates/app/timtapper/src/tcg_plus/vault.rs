/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:02:19.791532
+ Revised: 	2026/12/21 16:10:32.109900
*/

//! The sign-in's secret store, as the importer reads it: the token the sign-in saved (Windows Credential Manager, the
//! Android Keystore). A store that can't be read is logged by kind and reads as signed out; the token is never logged.

use timtapper_tcg_importer::TokenVault;
use timtapper_tcg_plus_session::TokenVault as SecretStore;

/// The TCG+ sign-in's secret store.
#[derive(Clone, Copy, Default)]
pub struct Vault;

impl TokenVault for Vault {
    fn load(&self) -> Option<String> {
        match SecretStore::tcg_plus().load() {
            Ok(token) => token.map(|token| token.as_str().to_owned()),
            Err(error) => {
                tracing::error!(target: "timtapper::tcg_plus", %error, "the TCG+ sign-in store couldn't be read");
                None
            }
        }
    }

    fn save(&self, token: &str) -> Result<(), String> {
        SecretStore::tcg_plus().save(token).map_err(|error| error.to_string())
    }
}

/// Keeps the token in the secret store (after a sign-in).
///
/// # Errors
/// The store refused it; the text says why (for the log).
pub fn keep(token: &str) -> Result<(), String> {
    Vault.save(token)
}

/// Forgets the saved sign-in.
///
/// # Errors
/// The store refused to forget it; the text says why (for the log).
pub fn forget() -> Result<(), String> {
    SecretStore::tcg_plus().forget().map_err(|error| error.to_string())
}

/// Whether a sign-in is saved (a store that can't be read says no, and logs it).
#[must_use]
pub fn signed_in() -> bool {
    Vault.load().is_some()
}
