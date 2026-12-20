/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:22.411823
+ Revised: 	2026/12/20 02:24:03.067319
*/

//! Preferences as one JSON object in a file.

use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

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
    /// The file exists but can't be read or isn't a JSON object of text.
    pub fn open(path: &Path) -> Result<Self, String> {
        let values = match std::fs::read_to_string(path) {
            Ok(text) => serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => BTreeMap::new(),
            Err(e) => return Err(format!("{}: {e}", path.display())),
        };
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

    /// Keeps `value` under `key` and writes the file (a `.part` file first, then moved into place). The value is
    /// remembered in memory only once the file is written: a refused write leaves the value as the file has it.
    ///
    /// # Errors
    /// The file can't be written; nothing changed.
    pub fn set(&mut self, key: &str, value: &str) -> Result<(), String> {
        let mut values = self.values.clone();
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
}

/// Writes `text` to `path` and syncs it to the disk before returning: the rename that follows must not reach the disk
/// ahead of the data, or a power cut leaves the settings file empty.
fn write_durably(path: &Path, text: &str) -> std::io::Result<()> {
    use std::io::Write;
    let mut file = std::fs::File::create(path)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()
}
