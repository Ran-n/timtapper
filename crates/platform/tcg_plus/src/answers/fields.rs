/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:49:41.594914
+ Revised: 	2026/12/24 11:55:33.101337
*/

//! How TCG+'s fields are read: a text sent as a number or as text, an integer or a count sent as a numeric string, a
//! percentage like "58.3%", and a field that may come as `null` (read as its default, like a missing one).

use serde::{Deserialize, Deserializer, de::Error as _};
use serde_json::Value;

/// A field sent as a number or as text, read as text (a member number keeps the zeros it is written with).
pub(crate) fn text_or_number<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    Ok(match Option::<Value>::deserialize(deserializer)? {
        Some(Value::String(text)) => Some(text),
        Some(Value::Number(number)) => Some(number.to_string()),
        _ => None,
    })
}

/// An integer sent as a number or as a numeric string.
pub(crate) fn int<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<i64>, D::Error> {
    match Option::<Value>::deserialize(deserializer)? {
        None => Ok(None),
        Some(Value::Number(number)) => number
            .as_i64()
            .map(Some)
            .ok_or_else(|| D::Error::custom("a whole number was expected")),
        Some(Value::String(text)) => text
            .trim()
            .parse()
            .map(Some)
            .map_err(|_| D::Error::custom("a whole number was expected")),
        Some(_) => Err(D::Error::custom("a whole number was expected")),
    }
}

/// A count sent as a number or as a numeric string ("4").
pub(crate) fn count<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<u32>, D::Error> {
    match int(deserializer)? {
        None => Ok(None),
        Some(value) => u32::try_from(value)
            .map(Some)
            .map_err(|_| D::Error::custom("a count out of range was given")),
    }
}

/// A percentage sent as text with its `%` ("58.3%", "0%", "100%"), read as a fraction (0.583, 0.0, 1.0). A bare
/// number is refused: without its `%` it can't be told from a fraction.
pub(crate) fn percent<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<f64>, D::Error> {
    let Some(text) = Option::<String>::deserialize(deserializer)? else {
        return Ok(None);
    };
    text.trim()
        .strip_suffix('%')
        .and_then(|number| number.trim().parse::<f64>().ok())
        .filter(|percent| (0.0..=100.0).contains(percent))
        .map(|percent| Some(percent / 100.0))
        .ok_or_else(|| D::Error::custom("a percentage (a number and %) was expected"))
}

/// The title an event goes by: its series', or its own when it is in no named series (a big organiser's event may come
/// with no series title, only its own: seen live on 2026-12-24). Trimmed; `None` when both are blank.
pub(crate) fn series_or_own(series: Option<&str>, own: Option<&str>) -> Option<String> {
    [series, own]
        .into_iter()
        .flatten()
        .map(str::trim)
        .find(|title| !title.is_empty())
        .map(str::to_owned)
}

/// A field that may come as `null`, read as its default.
pub(crate) fn or_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Default + Deserialize<'de>,
{
    Ok(Option::<T>::deserialize(deserializer)?.unwrap_or_default())
}
