/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/13 17:39:13.563816
+ Revised: 	2026/12/13 17:45:52.056765
*/

//! The assets a Windows release carries inside its own exe. dx puts a desktop build's stylesheets, pictures and fonts in
//! an `assets` folder beside the exe, and Dioxus serves `/assets/…` from there; the release ships one file (the
//! portable exe, and the installer installs only that file), so `packaging/windows/build-installer.py` appends the
//! folder to the exe and this module serves it from there. Layout, from the end of the file: the 8-byte magic
//! [`MAGIC`], the index's length and its offset (little-endian `u64`s), and before them the index, one
//! `<name>\t<offset>\t<length>\n` line per file (`name` relative to `assets`, `/`-separated; offsets from the start of
//! the file). A build without it (a build from source, which sits beside its folder) serves from the folder as dx made it.

use std::{
    collections::BTreeMap,
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    sync::LazyLock,
};

/// The bytes that end an exe with assets appended.
pub const MAGIC: &[u8; 8] = b"TTASSET1";
const TRAILER: u64 = 24;

/// Where each appended file is, in the exe at `path`.
#[derive(Debug, PartialEq, Eq)]
pub struct Bundle {
    path: PathBuf,
    files: BTreeMap<String, (u64, u64)>,
}

/// This exe's appended assets, read once; `None` when it carries none.
static OWN: LazyLock<Option<Bundle>> = LazyLock::new(|| {
    let exe = std::env::current_exe().ok()?;
    match Bundle::open(&exe) {
        Ok(found) => found,
        Err(e) => {
            tracing::error!(exe = %exe.display(), error = %e, "the exe's appended assets can't be read");
            None
        }
    }
});

impl Bundle {
    /// The assets appended to `path`; `Ok(None)` when it ends without [`MAGIC`].
    ///
    /// # Errors
    /// The file can't be read, or its index is damaged.
    pub fn open(path: &Path) -> std::io::Result<Option<Self>> {
        let mut file = File::open(path)?;
        let size = file.metadata()?.len();
        if size < TRAILER {
            return Ok(None);
        }
        let mut trailer = [0u8; 24];
        file.seek(SeekFrom::Start(size - TRAILER))?;
        file.read_exact(&mut trailer)?;
        if &trailer[16..] != MAGIC {
            return Ok(None);
        }
        let (offset, length) = (le(&trailer[..8]), le(&trailer[8..16]));
        if offset.checked_add(length).is_none_or(|end| end > size - TRAILER) {
            return Err(damaged("the index lies outside the file"));
        }
        let mut index = vec![0u8; usize::try_from(length).map_err(|_| damaged("the index is too big"))?];
        file.seek(SeekFrom::Start(offset))?;
        file.read_exact(&mut index)?;
        let files = parse(
            &String::from_utf8(index).map_err(|_| damaged("the index isn't UTF-8"))?,
            offset,
        )?;
        Ok(Some(Self {
            path: path.to_owned(),
            files,
        }))
    }

    /// The bytes of `name` (relative to `assets`), if appended.
    ///
    /// # Errors
    /// The exe can't be read.
    pub fn read(&self, name: &str) -> std::io::Result<Option<Vec<u8>>> {
        let Some(&(offset, length)) = self.files.get(name) else {
            return Ok(None);
        };
        let mut bytes = vec![0u8; usize::try_from(length).map_err(|_| damaged("a file is too big"))?];
        let mut file = File::open(&self.path)?;
        file.seek(SeekFrom::Start(offset))?;
        file.read_exact(&mut bytes)?;
        Ok(Some(bytes))
    }
}

/// The index's lines; every file must end before the index starts.
fn parse(index: &str, index_offset: u64) -> std::io::Result<BTreeMap<String, (u64, u64)>> {
    index
        .lines()
        .map(|line| {
            let mut parts = line.split('\t');
            let (Some(name), Some(offset), Some(length), None) =
                (parts.next(), parts.next(), parts.next(), parts.next())
            else {
                return Err(damaged("an index line isn't name, offset and length"));
            };
            let (offset, length) = (number(offset)?, number(length)?);
            if offset.checked_add(length).is_none_or(|end| end > index_offset) {
                return Err(damaged("a file lies past the index"));
            }
            Ok((name.to_owned(), (offset, length)))
        })
        .collect()
}

fn number(text: &str) -> std::io::Result<u64> {
    text.parse().map_err(|_| damaged("an offset or length isn't a number"))
}

fn le(bytes: &[u8]) -> u64 {
    u64::from_le_bytes(bytes.try_into().expect("8 bytes"))
}

fn damaged(why: &str) -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::InvalidData, format!("appended assets: {why}"))
}

/// The bytes of the asset at `url` (`/assets/<name>`) from this exe's appended assets: `None` when the exe carries
/// none or not that one (a failed read is logged).
#[must_use]
pub fn read(url: &str) -> Option<Vec<u8>> {
    let name = url.strip_prefix("/assets/")?;
    match OWN.as_ref()?.read(name) {
        Ok(bytes) => bytes,
        Err(e) => {
            tracing::error!(name, error = %e, "an appended asset can't be read");
            None
        }
    }
}

/// Serves `/assets/…` from the exe's appended assets, when it carries them; mounted once, in the app's root.
#[cfg(feature = "desktop")]
pub fn use_appended_assets() {
    use dioxus::desktop::wry::http::{Response, StatusCode};
    dioxus::prelude::use_hook(|| {
        if OWN.is_none() {
            return;
        }
        dioxus::desktop::window().register_asset_handler("assets".into(), |request, responder| {
            let path = request.uri().path().to_owned();
            let response = if let Some(body) = read(&path) {
                Response::builder().header("Content-Type", mime(&path)).body(body)
            } else {
                tracing::warn!(path, "no such appended asset");
                Response::builder().status(StatusCode::NOT_FOUND).body(Vec::new())
            };
            match response {
                Ok(response) => responder.respond(response),
                Err(e) => tracing::error!(path, error = %e, "an asset response can't be built"),
            }
        });
    });
}

/// The content type a file is served with, by its extension: a stylesheet served as anything but `text/css` is
/// ignored.
#[must_use]
pub fn mime(path: &str) -> &'static str {
    let extension = path.rsplit_once('.').map_or("", |(_, ext)| ext).to_ascii_lowercase();
    match extension.as_str() {
        "css" => "text/css",
        "html" => "text/html; charset=utf-8",
        "txt" => "text/plain; charset=utf-8",
        "js" => "text/javascript",
        "json" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "webp" => "image/webp",
        "ttf" => "font/ttf",
        "woff2" => "font/woff2",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests;
