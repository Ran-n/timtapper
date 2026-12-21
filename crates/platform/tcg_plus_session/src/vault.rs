/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:57:55.971503
+ Revised: 	2026/12/21 14:43:17.937894
*/

//! The secret store for the session token: the OS's own store (Windows Credential Manager, the Android Keystore), so
//! the token never sits in a file the app or a backup can read as plain text.

use crate::error::VaultError;
use crate::store;
use crate::token::Token;

/// The name the TCG+ token is kept under.
const TCG_PLUS_NAME: &str = "tcg_plus_token";

/// The store of one secret, by name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenVault {
    name: String,
}

impl TokenVault {
    /// The store of the TCG+ session token.
    #[must_use]
    pub fn tcg_plus() -> Self {
        Self::named(TCG_PLUS_NAME)
    }

    /// The store of the secret called `name` (letters, digits, `_`, `-`, `.`; the tests use their own names).
    #[must_use]
    pub fn named(name: &str) -> Self {
        Self { name: name.to_owned() }
    }

    /// The stored token, or `None` when nothing is stored.
    ///
    /// # Errors
    /// [`VaultError`] when the store refuses or the stored secret can't be read.
    pub fn load(&self) -> Result<Option<Token>, VaultError> {
        Ok(store::load(&self.name)?.map(Token::new))
    }

    /// Stores `token`, replacing any stored one.
    ///
    /// # Errors
    /// [`VaultError`] when the store refuses.
    pub fn save(&self, token: &str) -> Result<(), VaultError> {
        store::save(&self.name, token)
    }

    /// Removes the stored token; nothing stored is not an error.
    ///
    /// # Errors
    /// [`VaultError`] when the store refuses.
    pub fn forget(&self) -> Result<(), VaultError> {
        store::forget(&self.name)
    }
}
