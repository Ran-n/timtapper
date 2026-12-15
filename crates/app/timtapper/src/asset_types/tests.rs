/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/13 22:55:50.853400
+ Revised: 	2026/12/15 15:46:58.158143
*/

//! The content types assets are served with.

use std::path::Path;

use super::mime;

#[test]
fn stylesheets_and_pictures_get_their_content_types() {
    assert_eq!(mime("/assets/shared-dxh1.css"), "text/css");
    assert_eq!(mime("/assets/leaders-dxh2/OP01-001.WEBP"), "image/webp");
    assert_eq!(mime("/assets/flags/gl.svg"), "image/svg+xml");
    assert_eq!(mime("/assets/fonts/material-icons.woff2"), "font/woff2");
    assert_eq!(mime("/assets/fonts/Poppins-Regular.ttf"), "font/ttf");
    assert_eq!(mime("/assets/no-extension"), "application/octet-stream");
}

/// Every file in a crate's `assets` folder.
fn shipped_assets() -> Vec<String> {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut found = Vec::new();
    for layer in std::fs::read_dir(&crates).expect("the crates folder is readable") {
        for krate in std::fs::read_dir(layer.expect("a layer is readable").path()).expect("a layer is a folder") {
            let assets = krate.expect("a crate is readable").path().join("assets");
            if assets.is_dir() {
                files(&assets, &mut found);
            }
        }
    }
    assert!(found.len() > 10, "the asset folders were found: {found:?}");
    found
}

/// Every file under `dir`, at any depth.
fn files(dir: &Path, found: &mut Vec<String>) {
    for entry in std::fs::read_dir(dir).expect("an asset folder is readable") {
        let path = entry.expect("an asset folder entry is readable").path();
        if path.is_dir() {
            files(&path, found);
        } else {
            found.push(path.to_string_lossy().replace('\\', "/"));
        }
    }
}

/// Whether `file`'s extension is `extension`, in any case.
fn has_extension(file: &str, extension: &str) -> bool {
    Path::new(file)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case(extension))
}

#[test]
fn only_a_page_is_served_as_a_page() {
    // an old Android WebView has wry rewrite every text/html answer as a page, which breaks a font or picture
    let found = shipped_assets();
    let pages: Vec<_> = found
        .iter()
        .filter(|f| !has_extension(f, "html") && mime(f).starts_with("text/html"))
        .collect();
    assert!(pages.is_empty(), "served as pages: {pages:?}");
}

#[test]
fn stylesheets_use_nothing_android_11s_webview_lacks() {
    // Android 11's WebView 83 (a phone that never updated it) drops a rule it doesn't know: `inset` left every sheet
    // unsized, and `accent-color` (Chrome 93) left the update switch in the default blue. Flex `gap` (Chrome 84) isn't
    // used either (`ui/shared`'s styles tests check that, since a grid's `gap` is fine).
    const NEWER: [&str; 11] = [
        "accent-color",
        "inset:",
        "dvh",
        "svh",
        "lvh",
        "aspect-ratio",
        ":has(",
        ":is(",
        ":where(",
        "color-mix(",
        "@container",
    ];
    let mut found = Vec::new();
    for sheet in shipped_assets().iter().filter(|f| has_extension(f, "css")) {
        let text = std::fs::read_to_string(sheet).expect("a stylesheet is readable");
        let rules: String = text
            .split("/*")
            .map(|part| part.split_once("*/").map_or(part, |(_, rest)| rest))
            .collect();
        found.extend(
            NEWER
                .iter()
                .filter(|feature| rules.contains(**feature))
                .map(|feature| format!("{sheet}: {feature}")),
        );
    }
    assert!(found.is_empty(), "newer than Chrome 83: {found:?}");
}
