/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:33.349648
+ Revised: 	2026/12/15 11:36:56.625969
*/

//! Leader pictures: one downloaded by a leader update (in the data folder, or the browser's storage) wins over the
//! one bundled with this build, which a newer leader doesn't have. Screens get an image source; share cards get the
//! bytes.

use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
};

use base64::Engine;
use dioxus::prelude::*;
use timtapper_catalog_fetch::PortraitFolder;
use timtapper_ui_shared::Portraits;

/// The portraits bundled with this build, under their `<code>.webp` names.
const BUNDLED_PORTRAITS: Asset = asset!("/assets/leaders", AssetOptions::folder());

/// The folder leader updates download pictures into.
///
/// # Errors
/// The data folder can't be found.
#[cfg(not(target_arch = "wasm32"))]
pub fn folder() -> Result<timtapper_catalog_fetch::DirPortraits, String> {
    let dir = timtapper_paths::data_dir().map_err(|e| e.to_string())?;
    timtapper_catalog_fetch::DirPortraits::open(&dir.path().join("leaders"))
}

/// The browser storage leader updates keep pictures in.
///
/// # Errors
/// Never; the signature is every target's.
#[cfg(target_arch = "wasm32")]
#[expect(
    clippy::unnecessary_wraps,
    reason = "one signature on every target; the folder can fail natively"
)]
pub fn folder() -> Result<timtapper_catalog_fetch::BrowserPortraits, String> {
    Ok(timtapper_catalog_fetch::BrowserPortraits)
}

/// The URL of `code`'s bundled picture, if this build has one.
fn bundled_url(code: &str, bundled: &BTreeSet<String>) -> Option<String> {
    let file = timtapper_catalog::portrait::filename(code).ok()?;
    bundled.contains(code).then(|| format!("{BUNDLED_PORTRAITS}/{file}"))
}

/// The bytes of `code`'s picture: downloaded, else bundled; `None` when there is neither.
pub async fn bytes(code: &str) -> Option<Vec<u8>> {
    if let Some(bytes) = downloaded(code) {
        return Some(bytes);
    }
    let file = timtapper_catalog::portrait::filename(code).ok()?;
    let url = format!("{BUNDLED_PORTRAITS}/{file}");
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    if let Some(bytes) = crate::bundle::read(&url) {
        return Some(bytes); // a Windows release's own exe carries them
    }
    match dioxus::asset_resolver::read_asset_bytes(url).await {
        Ok(bytes) => Some(bytes),
        Err(e) => {
            tracing::debug!(code, error = %e, "no bundled portrait");
            None
        }
    }
}

fn downloaded(code: &str) -> Option<Vec<u8>> {
    match folder() {
        Ok(folder) => folder.read(code),
        Err(e) => {
            tracing::warn!(error = %e, "downloaded portraits unavailable");
            None
        }
    }
}

/// The downloaded pictures' folder as the app holds it: opened once, because opening it creates it on disk.
#[cfg(not(target_arch = "wasm32"))]
type Folder = timtapper_catalog_fetch::DirPortraits;
/// The browser's storage, as the app holds it.
#[cfg(target_arch = "wasm32")]
type Folder = timtapper_catalog_fetch::BrowserPortraits;

/// The app's [`Portraits`]: downloaded pictures as data URLs (remembered once read), bundled ones by URL.
pub struct AppPortraits {
    bundled: BTreeSet<String>,
    /// The downloaded pictures, opened once when the app starts; `None` (logged then) when they can't be opened.
    folder: Option<Folder>,
    seen: RefCell<BTreeMap<String, String>>,
}

impl AppPortraits {
    /// Pictures for the leaders bundled with this build (`bundled`, by card code) and any downloaded since.
    pub fn new(bundled: BTreeSet<String>) -> Self {
        let folder = match folder() {
            Ok(folder) => Some(folder),
            Err(e) => {
                tracing::warn!(error = %e, "downloaded portraits unavailable");
                None
            }
        };
        Self {
            bundled,
            folder,
            seen: RefCell::new(BTreeMap::new()),
        }
    }
}

impl Portraits for AppPortraits {
    fn src(&self, code: &str) -> Option<String> {
        if let Some(src) = self.seen.borrow().get(code) {
            return Some(src.clone());
        }
        let downloaded = self.folder.as_ref().and_then(|folder| folder.read(code));
        let src = match downloaded {
            Some(webp) => Some(format!(
                "data:image/webp;base64,{}",
                base64::engine::general_purpose::STANDARD.encode(webp)
            )),
            None => bundled_url(code, &self.bundled),
        }?;
        self.seen.borrow_mut().insert(code.to_owned(), src.clone());
        Some(src)
    }
}
