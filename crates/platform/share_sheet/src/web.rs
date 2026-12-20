/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:35:25.967756
+ Revised: 	2026/12/20 00:05:37.439286
*/

//! The web: the browser downloads the bytes through a temporary blob link.

use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{Blob, BlobPropertyBag, HtmlAnchorElement, Url};

use crate::{Delivery, ShareError, SharedFile, failed};

/// How long the blob's address stays valid: a browser may start the download a moment after the click.
const REVOKE_AFTER_MS: i32 = 60_000;

pub fn download(file: &SharedFile<'_>) -> Result<Delivery, ShareError> {
    let fail = |e: wasm_bindgen::JsValue| failed(file, format!("{e:?}"));
    let parts = js_sys::Array::of1(&js_sys::Uint8Array::from(file.bytes));
    let options = BlobPropertyBag::new();
    options.set_type(file.mime);
    let blob = Blob::new_with_u8_array_sequence_and_options(&parts, &options).map_err(fail)?;
    let url = Url::create_object_url_with_blob(&blob).map_err(fail)?;
    let document = web_sys::window()
        .and_then(|w| w.document())
        .ok_or_else(|| failed(file, "no document"))?;
    let body = document.body().ok_or_else(|| failed(file, "no page body"))?;
    let link: HtmlAnchorElement = document.create_element("a").map_err(fail)?.unchecked_into();
    link.set_href(&url);
    link.set_download(file.name);
    // a browser follows a link only while it is in the page: attached, clicked, then taken out again
    body.append_child(&link).map_err(fail)?;
    link.click();
    // the download has started at the click: a step that fails after it is logged, not reported as a failed share
    if let Err(error) = body.remove_child(&link) {
        tracing::warn!(?error, "a download's link wasn't removed from the page");
    }
    if let Err(error) = revoke_later(&url) {
        tracing::warn!(?error, "a download's address isn't released");
    }
    Ok(Delivery::Saved)
}

/// Revokes the blob's address once [`REVOKE_AFTER_MS`] have passed, so the download it started can still begin.
fn revoke_later(url: &str) -> Result<(), wasm_bindgen::JsValue> {
    let url = url.to_owned();
    let revoke = Closure::once_into_js(move || {
        if let Err(error) = Url::revoke_object_url(&url) {
            tracing::warn!(?error, "a download's address wasn't released");
        }
    });
    let window = web_sys::window().ok_or_else(|| wasm_bindgen::JsValue::from_str("no window"))?;
    window
        .set_timeout_with_callback_and_timeout_and_arguments_0(revoke.unchecked_ref(), REVOKE_AFTER_MS)
        .map(drop)
}
