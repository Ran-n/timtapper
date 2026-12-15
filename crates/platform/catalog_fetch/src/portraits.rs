/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:20.533996
+ Revised: 	2026/12/15 11:36:57.329173
*/

//! Where downloaded portraits are kept: a folder in the data folder on Windows and Android (`<data>/leaders/`, as
//! the Python app kept them), the browser's local storage on the web. Bundled portraits ship with the app and are
//! never stored here.

/// A place downloaded portraits are kept, by card code.
pub trait PortraitFolder {
    /// Whether `code` has a portrait here.
    fn has(&self, code: &str) -> bool;
    /// Keeps `webp` as `code`'s portrait, whole or not at all.
    ///
    /// # Errors
    /// The reason it couldn't be written (a full or read-only folder, a code that is no card code).
    fn save(&self, code: &str, webp: &[u8]) -> Result<(), String>;
    /// `code`'s portrait, `None` when there is none.
    fn read(&self, code: &str) -> Option<Vec<u8>>;
}

#[cfg(not(target_arch = "wasm32"))]
pub use native::DirPortraits;
#[cfg(target_arch = "wasm32")]
pub use web::BrowserPortraits;

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use std::path::{Path, PathBuf};

    use timtapper_catalog::portrait::filename;

    use super::PortraitFolder;

    /// Portraits as `<code>.webp` files in one folder.
    #[derive(Debug, Clone)]
    pub struct DirPortraits {
        dir: PathBuf,
    }

    impl DirPortraits {
        /// The portraits in `dir`, created when missing.
        ///
        /// # Errors
        /// The reason the folder couldn't be created.
        pub fn open(dir: &Path) -> Result<Self, String> {
            std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
            Ok(Self { dir: dir.to_owned() })
        }

        fn path(&self, code: &str) -> Option<PathBuf> {
            filename(code).ok().map(|name| self.dir.join(name))
        }
    }

    /// Drops a half-written file rather than leave it behind for good; failing that is logged.
    fn remove_partial(partial: &Path) {
        match std::fs::remove_file(partial) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                tracing::warn!(file = %partial.display(), error = %e, "could not remove a half-written portrait");
            }
            _ => {}
        }
    }

    impl PortraitFolder for DirPortraits {
        fn has(&self, code: &str) -> bool {
            self.path(code).is_some_and(|p| p.is_file())
        }

        /// Writes to `<code>.webp.part` beside the portrait, then moves it into place: an app killed mid-write
        /// leaves no half portrait, which would count as downloaded and never be fetched again.
        fn save(&self, code: &str, webp: &[u8]) -> Result<(), String> {
            let path = self.path(code).ok_or_else(|| format!("not a card code: {code:?}"))?;
            let partial = path.with_extension("webp.part");
            let written = std::fs::write(&partial, webp).and_then(|()| std::fs::rename(&partial, &path));
            written.map_err(|e| {
                remove_partial(&partial);
                format!("{}: {e}", path.display())
            })
        }

        fn read(&self, code: &str) -> Option<Vec<u8>> {
            let path = self.path(code)?;
            match std::fs::read(&path) {
                Ok(bytes) => Some(bytes),
                // no portrait yet is the normal case; any other failure is worth a line in the log
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => None,
                Err(err) => {
                    tracing::warn!(file = %path.display(), error = %err, "a saved portrait couldn't be read");
                    None
                }
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod web {
    use base64::{Engine, engine::general_purpose::STANDARD};
    use timtapper_catalog::is_card_code;

    use super::PortraitFolder;

    const PREFIX: &str = "timtapper.portrait.";

    /// Portraits in the browser's local storage, base64 under `timtapper.portrait.<code>`.
    #[derive(Debug, Clone, Default)]
    pub struct BrowserPortraits;

    fn storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok().flatten()
    }

    impl PortraitFolder for BrowserPortraits {
        fn has(&self, code: &str) -> bool {
            self.read(code).is_some()
        }

        fn save(&self, code: &str, webp: &[u8]) -> Result<(), String> {
            if !is_card_code(code) {
                return Err(format!("not a card code: {code:?}"));
            }
            let storage = storage().ok_or("the browser offers no local storage")?;
            storage
                .set_item(&format!("{PREFIX}{code}"), &STANDARD.encode(webp))
                .map_err(|e| format!("{code}: {e:?}"))
        }

        fn read(&self, code: &str) -> Option<Vec<u8>> {
            let key = format!("{PREFIX}{code}");
            let text = match storage()?.get_item(&key) {
                Ok(text) => text?,
                Err(error) => {
                    tracing::warn!(key, ?error, "the browser couldn't read a saved portrait");
                    return None;
                }
            };
            match STANDARD.decode(text) {
                Ok(bytes) => Some(bytes),
                Err(error) => {
                    tracing::warn!(key, %error, "a saved portrait isn't base64: ignored");
                    None
                }
            }
        }
    }
}
