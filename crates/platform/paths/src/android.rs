/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:35:25.548664
+ Revised: 	2026/12/05 21:44:41.887864
*/

//! Android: the app's private files folder, `Context.getFilesDir()`.

use jni::objects::JString;

/// The absolute path of the app's files folder.
pub fn files_dir() -> Result<std::path::PathBuf, String> {
    timtapper_android::with_activity(|env, activity| {
        let dir = env.call_method(activity, "getFilesDir", "()Ljava/io/File;", &[])?.l()?;
        let path = env
            .call_method(&dir, "getAbsolutePath", "()Ljava/lang/String;", &[])?
            .l()?;
        let path: String = env.get_string(&JString::from(path))?.into();
        Ok(std::path::PathBuf::from(path))
    })
    .map_err(|e| e.to_string())
}
