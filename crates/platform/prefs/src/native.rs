/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:22.411823
+ Revised: 	2026/12/20 12:27:07.711540
*/

//! Preferences as one JSON object in a file.

use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

/// Why a settings file couldn't be opened. The two are told apart: a broken file is kept aside, while one that can't
/// be read right now (locked, no permission) may read fine at the next try and is never treated as broken.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenError {
    /// The file is there but isn't a JSON object of text (the message names it).
    Corrupt(String),
    /// The file is there but can't be read (the message names it).
    Unreadable(String),
}

impl std::fmt::Display for OpenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Corrupt(why) | Self::Unreadable(why) => f.write_str(why),
        }
    }
}

impl std::error::Error for OpenError {}

/// Text values by key, kept in a JSON file.
#[derive(Debug, Clone)]
pub struct Prefs {
    path: PathBuf,
    values: BTreeMap<String, String>,
}

impl Prefs {
    /// The values in `path`; none when the file doesn't exist yet.
    ///
    /// # Errors
    /// The file exists but can't be read ([`OpenError::Unreadable`]) or isn't a JSON object of text
    /// ([`OpenError::Corrupt`]).
    pub fn open(path: &Path) -> Result<Self, OpenError> {
        let values = read_disk(path)?.unwrap_or_default();
        Ok(Self {
            path: path.to_owned(),
            values,
        })
    }

    /// No values, kept in `path` from the next [`Prefs::set`] on: for a file [`Prefs::open`] couldn't read, which
    /// the first saved setting then replaces.
    #[must_use]
    pub fn empty(path: &Path) -> Self {
        Self {
            path: path.to_owned(),
            values: BTreeMap::new(),
        }
    }

    /// The value under `key` (owned, as the web's storage hands it out, so callers read both the same way).
    #[must_use]
    pub fn get(&self, key: &str) -> Option<String> {
        self.values.get(key).cloned()
    }

    /// Keeps `value` under `key` in the file, which is read again first, so a value another copy of the app saved
    /// since this one opened the file is kept (only this key changes). The write goes to a `.part` file, then is moved
    /// into place. The memory then holds exactly what was written, and only once the file is written: a refused write
    /// leaves memory as it was.
    ///
    /// A file that is gone is written from memory. A broken file is kept aside first (see [`keep_aside`]), then
    /// written from memory. A file that can't be read is an error and is left alone.
    ///
    /// Two copies saving at the very same instant can still lose one of the two values: the read and the write are
    /// not one step, and the file is not locked between them.
    ///
    /// # Errors
    /// The file can't be read or written, or a broken file can't be kept aside; nothing changed.
    pub fn set(&mut self, key: &str, value: &str) -> Result<(), String> {
        let mut values = self.on_disk()?;
        values.insert(key.to_owned(), value.to_owned());
        let text = serde_json::to_string_pretty(&values).map_err(|e| e.to_string())?;
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        let partial = self.path.with_extension("json.part");
        write_durably(&partial, &text)
            .and_then(|()| std::fs::rename(&partial, &self.path))
            .map_err(|e| format!("{}: {e}", self.path.display()))?;
        self.values = values;
        Ok(())
    }

    /// What the file holds now, the base of the next write: the file's values when it reads, the memory's when there
    /// is no file, and the memory's after a broken file is kept aside.
    fn on_disk(&self) -> Result<BTreeMap<String, String>, String> {
        match read_disk(&self.path) {
            Ok(Some(values)) => Ok(values),
            Ok(None) => Ok(self.values.clone()),
            Err(OpenError::Unreadable(why)) => Err(why),
            Err(OpenError::Corrupt(why)) => {
                let kept = keep_aside(&self.path)?;
                tracing::warn!(kept = %kept.display(), error = %why, "broken settings kept aside before a save");
                Ok(self.values.clone())
            }
        }
    }
}

/// Moves a broken settings file at `path` aside, to `settings.unreadable.json` beside it (or a stamped name when that
/// one is taken, so an earlier kept file is never replaced). Returns the new path.
///
/// # Errors
/// The file can't be moved; it stays where it was.
pub fn keep_aside(path: &Path) -> Result<PathBuf, String> {
    let kept = free_name(path);
    std::fs::rename(path, &kept).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(kept)
}

/// The first name beside `path` that holds no file: `<stem>.unreadable.json`, else one with a time stamp.
fn free_name(path: &Path) -> PathBuf {
    let first = path.with_extension("unreadable.json");
    if !first.exists() {
        return first;
    }
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    path.with_extension(format!("unreadable-{stamp}.json"))
}

/// The values the file at `path` holds: `None` when there is no file, else its values, or why it can't be read.
fn read_disk(path: &Path) -> Result<Option<BTreeMap<String, String>>, OpenError> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) if e.kind() == std::io::ErrorKind::InvalidData => {
            return Err(OpenError::Corrupt(format!("{}: {e}", path.display())));
        }
        Err(e) => return Err(OpenError::Unreadable(format!("{}: {e}", path.display()))),
    };
    serde_json::from_str(&text)
        .map(Some)
        .map_err(|e| OpenError::Corrupt(format!("{}: {e}", path.display())))
}

/// Writes `text` to `path` and syncs it to the disk before returning: the rename that follows must not reach the disk
/// ahead of the data, or a power cut leaves the settings file empty.
fn write_durably(path: &Path, text: &str) -> std::io::Result<()> {
    use std::io::Write;
    let mut file = std::fs::File::create(path)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()
}
