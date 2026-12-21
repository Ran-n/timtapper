/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:02:19.791532
+ Revised: 	2026/12/21 16:42:14.835597
*/

//! The sign-in's secret store, as the owner and the port use it: the token the sign-in saved (Windows Credential
//! Manager, the Android Keystore). A store that can't be read is logged by kind and reads as signed out; the token is
//! never logged. A driven build keeps its fake sign-in in a file of its data folder instead (see `setup`).

use std::rc::Rc;

use timtapper_tcg_importer::TokenVault;

/// Where the token is kept. Each method's error is the store's own words, for the log.
pub trait Secrets {
    /// The saved token, `None` when there is none.
    ///
    /// # Errors
    /// The store can't be read.
    fn load(&self) -> Result<Option<String>, String>;
    /// Keeps `token` in place of the one saved.
    ///
    /// # Errors
    /// The store refused it.
    fn save(&self, token: &str) -> Result<(), String>;
    /// Forgets the saved token.
    ///
    /// # Errors
    /// The store refused to forget it.
    fn forget(&self) -> Result<(), String>;
}

/// The sign-in's secret store, shared by the owner (through the importer's `TokenVault`) and the port.
#[derive(Clone)]
pub struct Vault(pub Rc<dyn Secrets>);

impl Vault {
    /// The store the build uses: the platform's secret store, or a driven build's file.
    #[must_use]
    pub fn system() -> Self {
        Self(Rc::new(system::Store))
    }

    /// Whether a sign-in is saved (a store that can't be read says no, and logs it).
    #[must_use]
    pub fn signed_in(&self) -> bool {
        self.saved_token().is_some()
    }

    fn saved_token(&self) -> Option<String> {
        match self.0.load() {
            Ok(token) => token,
            Err(error) => {
                tracing::error!(target: "timtapper::tcg_plus", %error, "the TCG+ sign-in store couldn't be read");
                None
            }
        }
    }

    /// Keeps the token (after a sign-in).
    ///
    /// # Errors
    /// The store refused it; the text says why (for the log).
    pub fn keep(&self, token: &str) -> Result<(), String> {
        self.0.save(token)
    }

    /// Forgets the saved sign-in.
    ///
    /// # Errors
    /// The store refused to forget it; the text says why (for the log).
    pub fn forget(&self) -> Result<(), String> {
        self.0.forget()
    }
}

impl TokenVault for Vault {
    fn load(&self) -> Option<String> {
        self.saved_token()
    }

    fn save(&self, token: &str) -> Result<(), String> {
        self.0.save(token)
    }
}

/// The platform's secret store (release builds).
#[cfg(not(feature = "test-driver"))]
mod system {
    use timtapper_tcg_plus_session::TokenVault as SecretStore;

    use super::Secrets;

    pub struct Store;

    impl Secrets for Store {
        fn load(&self) -> Result<Option<String>, String> {
            let token = SecretStore::tcg_plus().load().map_err(|error| error.to_string())?;
            Ok(token.map(|token| token.as_str().to_owned()))
        }

        fn save(&self, token: &str) -> Result<(), String> {
            SecretStore::tcg_plus().save(token).map_err(|error| error.to_string())
        }

        fn forget(&self) -> Result<(), String> {
            SecretStore::tcg_plus().forget().map_err(|error| error.to_string())
        }
    }
}

/// A driven build's fake sign-in: a file in its data folder (never the platform's store, which a test must not touch).
#[cfg(feature = "test-driver")]
mod system {
    use std::path::PathBuf;

    use super::Secrets;

    pub const FILE: &str = "tcg_plus_vault.txt";

    pub struct Store;

    fn path() -> Result<PathBuf, String> {
        let dir = timtapper_paths::data_dir().map_err(|error| error.to_string())?;
        Ok(dir.path().join(FILE))
    }

    impl Secrets for Store {
        fn load(&self) -> Result<Option<String>, String> {
            match std::fs::read_to_string(path()?) {
                Ok(text) => Ok(Some(text.trim().to_owned()).filter(|token| !token.is_empty())),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
                Err(error) => Err(error.to_string()),
            }
        }

        fn save(&self, token: &str) -> Result<(), String> {
            std::fs::write(path()?, token).map_err(|error| error.to_string())
        }

        fn forget(&self) -> Result<(), String> {
            match std::fs::remove_file(path()?) {
                Ok(()) => Ok(()),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(error) => Err(error.to_string()),
            }
        }
    }
}
