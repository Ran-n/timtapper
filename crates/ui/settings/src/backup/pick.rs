/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 02:29:08.514328
+ Revised: 	2026/12/15 13:13:14.670279
*/

//! Picking a backup on Android, where Dioxus 0.7.10's mobile build answers a file input with no file: the
//! activity's document picker (`timtapper_android::open_picker`) hands the file back to the page through
//! `window.timtapperPicked`, which passes it on here. Elsewhere the file input does the picking, and this is never
//! called.

/// What the document picker handed back.
#[cfg_attr(
    not(target_os = "android"),
    expect(dead_code, reason = "only Android's picker builds one")
)]
pub enum Picked {
    /// The file's bytes.
    Bytes(Vec<u8>),
    /// A file larger than a backup can be, left unread past the limit.
    TooLarge,
}

/// The picked file, `None` when the picker was closed.
///
/// # Errors
/// Why the file couldn't be picked or read.
#[cfg(target_os = "android")]
pub async fn pick_backup() -> Result<Option<Picked>, String> {
    use base64::Engine;
    use dioxus::prelude::document;

    let mut answer = document::eval("window.timtapperPicked = (picked) => dioxus.send(picked);");
    timtapper_android::open_picker("application/json").map_err(|e| e.to_string())?;
    let picked: serde_json::Value = answer.recv().await.map_err(|e| e.to_string())?;
    if picked.is_null() {
        return Ok(None);
    }
    if let Some(error) = picked.get("error").and_then(serde_json::Value::as_str) {
        return Err(error.to_owned());
    }
    if picked.get("tooLarge").and_then(serde_json::Value::as_bool) == Some(true) {
        return Ok(Some(Picked::TooLarge));
    }
    let data = picked
        .get("data")
        .and_then(serde_json::Value::as_str)
        .ok_or("the picker sent no file")?;
    base64::engine::general_purpose::STANDARD
        .decode(data)
        .map(|bytes| Some(Picked::Bytes(bytes)))
        .map_err(|e| e.to_string())
}

/// Never called off Android (the file input picks there).
///
/// # Errors
/// Always: there is no picker to open.
#[cfg(not(target_os = "android"))]
#[expect(clippy::unused_async, reason = "one signature on every target")]
pub async fn pick_backup() -> Result<Option<Picked>, String> {
    Err("no document picker on this platform".into())
}
