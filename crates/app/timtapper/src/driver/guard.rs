/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:34:50.951533
+ Revised: 	2026/12/07 00:01:46.954856
*/

//! Where the test driver may run: never on a person's real data.

/// `Ok` when the app runs on scratch data; otherwise why the driver refuses.
///
/// # Errors
/// The data is the person's real data (or can't be told apart from it).
pub fn guard() -> Result<(), String> {
    check()
}

#[cfg(target_os = "android")]
fn check() -> Result<(), String> {
    // the driven APK is its own package, so its files folder is never the real app's
    let cmdline = std::fs::read("/proc/self/cmdline").map_err(|e| format!("could not read the package name: {e}"))?;
    let package = String::from_utf8_lossy(cmdline.split(|b| *b == 0).next().unwrap_or_default()).into_owned();
    if package.ends_with(".driven") {
        Ok(())
    } else {
        Err(format!("package {package} is not the driven build"))
    }
}

#[cfg(target_arch = "wasm32")]
fn check() -> Result<(), String> {
    // a page served from this machine has its own origin, so its database is never the published site's
    let location = js_sys::Reflect::get(&js_sys::global(), &"location".into()).map_err(|_| "no location".to_owned())?;
    let host = js_sys::Reflect::get(&location, &"hostname".into())
        .ok()
        .and_then(|h| h.as_string())
        .unwrap_or_default();
    if matches!(host.as_str(), "127.0.0.1" | "localhost") {
        Ok(())
    } else {
        Err(format!("served from {host}, not from this machine"))
    }
}

#[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
fn check() -> Result<(), String> {
    match timtapper_paths::data_dir() {
        Ok(timtapper_paths::DataDir::Override(_)) => Ok(()),
        Ok(timtapper_paths::DataDir::Platform(dir) | timtapper_paths::DataDir::Legacy(dir)) => Err(format!(
            "{} is the real data folder: set {}",
            dir.display(),
            timtapper_paths::OVERRIDE_ENV
        )),
        Err(e) => Err(e.to_string()),
    }
}
