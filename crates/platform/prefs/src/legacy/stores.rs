/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/08 06:32:59.749337
+ Revised: 	2026/12/15 12:49:58.703300
*/

//! Reading each platform's Python store (the formats are in the parent module's notes).

use std::collections::BTreeMap;

#[cfg(target_arch = "wasm32")]
use super::CARRIED;
use super::Found;

/// The text values of the Windows store, `shared_preferences.json` (other values, numbers or lists, are left out).
///
/// # Errors
/// The text isn't a JSON object.
pub fn from_json(text: &str) -> Result<BTreeMap<String, String>, String> {
    let object: serde_json::Map<String, serde_json::Value> =
        serde_json::from_str(text).map_err(|e| format!("not a settings object: {e}"))?;
    Ok(object
        .into_iter()
        .filter_map(|(key, value)| value.as_str().map(|text| (key, text.to_owned())))
        .collect())
}

/// The text values of the Android store, `FlutterSharedPreferences.xml`: each `<string name="…">…</string>`.
///
/// # Errors
/// The text has no `<map>`, so it isn't a settings file.
pub fn from_xml(text: &str) -> Result<BTreeMap<String, String>, String> {
    let Some(map) = text.find("<map") else {
        return Err("not a settings file: no <map>".into());
    };
    // a file cut short (a full disk, a copy stopped) has values but no closing tag: it's refused, not carried over
    if !text[map..].contains("</map>") {
        return Err("a truncated settings file: no </map>".into());
    }
    let mut values = BTreeMap::new();
    let mut rest = text;
    while let Some(start) = rest.find("<string name=\"") {
        let after = &rest[start + "<string name=\"".len()..];
        let Some((name, after)) = after.split_once('"') else {
            break;
        };
        let Some((head, after)) = after.split_once('>') else {
            break;
        };
        if head.trim_end().ends_with('/') {
            values.insert(unescape(name), String::new());
            rest = after;
            continue;
        }
        let Some((body, after)) = after.split_once("</string>") else {
            break;
        };
        values.insert(unescape(name), unescape(body));
        rest = after;
    }
    Ok(values)
}

/// A web store value: the plugin JSON-encodes each one (`"es"`); `None` for anything but a JSON string.
#[must_use]
pub fn from_web_value(raw: &str) -> Option<String> {
    serde_json::from_str::<String>(raw).ok()
}

/// XML text with its entities (`&amp;`, `&#233;`…) turned back into characters; an unknown one stays as written.
fn unescape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        let tail = &rest[amp..];
        if let Some((c, end)) = tail.find(';').and_then(|end| entity(&tail[1..end]).map(|c| (c, end))) {
            out.push(c);
            rest = &tail[end + 1..];
        } else {
            out.push('&');
            rest = &tail[1..];
        }
    }
    out.push_str(rest);
    out
}

fn entity(name: &str) -> Option<char> {
    match name {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        _ => {
            let code = match name.strip_prefix("#x").or_else(|| name.strip_prefix("#X")) {
                Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                None => name.strip_prefix('#')?.parse().ok()?,
            };
            char::from_u32(code)
        }
    }
}

/// The Python store in `path` (JSON, or Android's XML for a `.xml` file); `None` when there's no such file.
///
/// # Errors
/// The file exists but can't be read or parsed.
#[cfg(not(target_arch = "wasm32"))]
pub fn read_file(path: &std::path::Path) -> Found {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let xml = path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("xml"));
    let values = if xml { from_xml(&text) } else { from_json(&text) };
    values.map(Some).map_err(|e| format!("{}: {e}", path.display()))
}

/// The Python values in this page's local storage; `None` when it holds none of them.
///
/// # Errors
/// The browser offers no local storage.
#[cfg(target_arch = "wasm32")]
pub fn read_web() -> Found {
    let storage = web_sys::window()
        .ok_or("no browser window")?
        .local_storage()
        .map_err(|e| format!("{e:?}"))?
        .ok_or("the browser offers no local storage")?;
    let values: BTreeMap<String, String> = CARRIED
        .iter()
        .filter_map(|(key, _)| {
            let raw = storage.get_item(key).ok()??;
            Some((key.to_string(), from_web_value(&raw).unwrap_or(raw)))
        })
        .collect();
    Ok((!values.is_empty()).then_some(values))
}
