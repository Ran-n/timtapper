/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:35:25.967756
+ Revised: 	2026/12/05 21:44:43.256786
*/

//! The web: the browser downloads the bytes through a temporary blob link.

use wasm_bindgen::JsCast;
use web_sys::{Blob, BlobPropertyBag, HtmlAnchorElement, Url};

use crate::{Delivery, ShareError, SharedFile, failed};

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
    let link: HtmlAnchorElement = document.create_element("a").map_err(fail)?.unchecked_into();
    link.set_href(&url);
    link.set_download(file.name);
    link.click();
    Url::revoke_object_url(&url).map_err(fail)?;
    Ok(Delivery::Saved)
}
