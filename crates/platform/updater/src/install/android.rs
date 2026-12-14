/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 02:05:29.189794
+ Revised: 	2026/12/14 18:34:51.059254
*/

//! Android: the verified APK goes to the system's package installer through a `PackageInstaller` session
//! (`MainActivity.installApk` and `packaging/android/UpdateInstaller.kt`), Android's API for an app updating itself;
//! Android then asks the person, and refuses an APK signed with another key or of a lower version code. Downloads
//! live in the app's cache folder.

use std::path::{Path, PathBuf};

use jni::objects::{JString, JValue};
use timtapper_android::{JniError, with_activity};

use super::InstallError;

/// The app's cache folder.
pub fn cache_dir() -> Result<PathBuf, InstallError> {
    with_activity(|env, activity| {
        let dir = env.call_method(activity, "getCacheDir", "()Ljava/io/File;", &[])?.l()?;
        let path = env
            .call_method(&dir, "getAbsolutePath", "()Ljava/lang/String;", &[])?
            .l()?;
        let path: String = env.get_string(&JString::from(path))?.into();
        Ok::<_, JniError>(PathBuf::from(path))
    })
    .map_err(|e| InstallError(format!("no cache folder: {e}")))
}

/// Hands the APK at `apk` to the package installer.
///
/// # Errors
/// [`InstallError`] when Android refused to start it, or first wants the person to allow installs from the app
/// (its settings screen is then open).
pub fn hand_to_installer(apk: &Path) -> Result<(), InstallError> {
    let refusal = with_activity(|env, activity| {
        let path = env.new_string(apk.display().to_string())?;
        let answer = env
            .call_method(
                activity,
                "installApk",
                "(Ljava/lang/String;)Ljava/lang/String;",
                &[JValue::Object(&path)],
            )?
            .l()?;
        if answer.is_null() {
            return Ok(None);
        }
        let refusal: String = env.get_string(&JString::from(answer))?.into();
        Ok::<_, JniError>(Some(refusal))
    })
    .map_err(|e| InstallError(e.to_string()))?;
    refusal.map_or(Ok(()), |why| Err(InstallError(why)))
}
