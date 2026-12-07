/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:33.209867
+ Revised: 	2026/12/05 21:44:33.209867
*/

//! The system's language (the browser's on the web), for an install that hasn't chosen one in Settings.

/// The system's language tag, e.g. `"es-ES"`, if the platform tells.
pub fn system() -> Option<String> {
    let system = sys_locale::get_locale();
    tracing::info!(system = ?system, "system language");
    system
}
