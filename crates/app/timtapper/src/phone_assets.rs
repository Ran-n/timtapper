/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/13 22:55:50.889154
+ Revised: 	2026/12/13 23:01:17.771354
*/

//! Android's `/assets/…`, served from the APK with their real content types. Dioxus answers every extension it
//! doesn't know (fonts, PNG, WebP) as `text/html`, and on a `WebView` without document-start scripts (Android 11's
//! `WebView` 83) wry then parses each such answer as a page to add Dioxus's start script, which mangles the file: the
//! app showed no fonts, icons or pictures there. The bytes still come from Dioxus's resolver.

use dioxus::mobile::wry::http::{HeaderValue, Response, StatusCode, header::CONTENT_TYPE};

use crate::asset_types::mime;

/// Mounts the handler once, in the app's root.
pub fn use_typed_assets() {
    dioxus::prelude::use_hook(|| {
        dioxus::mobile::window().register_asset_handler("assets".into(), |request, responder| {
            if let Some(response) = typed(request.uri().path()) {
                responder.respond(response);
            }
        });
    });
}

/// The APK's file at `path` with its real content type; a missing one is Dioxus's 404, a failure a 500 (`None`
/// only if not even that can be built).
fn typed(path: &str) -> Option<Response<Vec<u8>>> {
    let mut response = match dioxus::asset_resolver::native::serve_asset(path) {
        Ok(response) => response,
        Err(e) => {
            tracing::error!(path, error = %e, "an APK asset can't be served");
            return Response::builder()
                .status(StatusCode::INTERNAL_SERVER_ERROR)
                .body(Vec::new())
                .ok();
        }
    };
    if response.status() == StatusCode::OK {
        response
            .headers_mut()
            .insert(CONTENT_TYPE, HeaderValue::from_static(mime(path)));
    } else {
        tracing::warn!(path, status = %response.status(), "no such asset in the APK");
    }
    Some(response)
}
