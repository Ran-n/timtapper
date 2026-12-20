/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:07.495435
+ Revised: 	2026/12/20 02:24:02.756412
*/

//! A leader as the card lists and the bundled `leaders.json` give it, and that file's format: the leaders, the
//! set ids they were built from, and each set's release date.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::ser::{PrettyFormatter, Serializer};

use crate::{CatalogError, day::is_iso_day};

/// One leader card from a card list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeaderRecord {
    /// The card code, e.g. `"OP01-001"`.
    pub code: String,
    /// The bare character name.
    pub name: String,
    /// The set it was printed in, from its code.
    pub set_code: String,
    /// The set's name, when the list gives one.
    #[serde(default)]
    pub set_name: Option<String>,
    /// Its colours, in the card's order.
    pub colors: Vec<String>,
}

/// The catalogue shipped with the app (`assets/data/leaders.json`), written by the `leaders` tool.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bundled {
    /// When it was built, UTC, as `stamp_from_unix` writes it (`YYYY-MM-DDTHH:MM:SSZ`); older builds wrote the day alone
    /// (`YYYY-MM-DD`), which still compares correctly against the newer form.
    #[serde(default)]
    pub generated: Option<String>,
    /// The set and starter deck ids it covers (`"OP-01"`, `"ST-21"`): a new one online means new leaders.
    #[serde(default)]
    pub sources: Vec<String>,
    /// Set code to its English release day (`YYYY-MM-DD`).
    #[serde(default)]
    pub releases: BTreeMap<String, String>,
    /// Every leader, sorted by code.
    pub leaders: Vec<LeaderRecord>,
}

impl Bundled {
    /// Reads a `leaders.json`.
    ///
    /// # Errors
    /// [`CatalogError::Invalid`] for JSON not in this format or a release date that is no calendar day.
    pub fn parse(json: &str) -> Result<Self, CatalogError> {
        let bundled: Self = serde_json::from_str(json).map_err(|e| CatalogError::Invalid(e.to_string()))?;
        if let Some((code, day)) = bundled.releases.iter().find(|(_, day)| !is_iso_day(day)) {
            return Err(CatalogError::Invalid(format!(
                "set {code}: release date {day:?} is no day"
            )));
        }
        Ok(bundled)
    }

    /// The file's text, laid out as the Python builder wrote it (`json.dumps(…, ensure_ascii=False, indent=1)` and a
    /// final newline), so a rebuild only shows real changes in a diff.
    ///
    /// # Errors
    /// [`CatalogError::Invalid`] if serialising fails (it can't: every value is text or a list of text).
    pub fn to_json(&self) -> Result<String, CatalogError> {
        let mut out = Vec::new();
        let mut writer = Serializer::with_formatter(&mut out, PrettyFormatter::with_indent(b" "));
        self.serialize(&mut writer)
            .map_err(|e| CatalogError::Invalid(e.to_string()))?;
        out.push(b'\n');
        String::from_utf8(out).map_err(|e| CatalogError::Invalid(e.to_string()))
    }
}
