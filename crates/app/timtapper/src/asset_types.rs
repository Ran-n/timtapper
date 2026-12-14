/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/13 22:55:50.817939
+ Revised: 	2026/12/13 23:01:17.696972
*/

//! The content type each served asset is answered with, by its extension. A stylesheet served as anything but
//! `text/css` is ignored, and on Android anything served as `text/html` is rewritten as a page: wry adds the start
//! scripts to every `text/html` answer on a `WebView` without document-start scripts (Android 11's `WebView` 83), which
//! mangles a font or picture. So nothing but a page is ever `text/html` here.

/// The content type for the file at `path`.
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
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "ttf" => "font/ttf",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests;
