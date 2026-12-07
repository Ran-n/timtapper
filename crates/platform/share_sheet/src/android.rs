/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:35:25.843614
+ Revised: 	2026/12/06 02:32:20.917442
*/

//! Android: the activity's `shareFile` (`packaging/android/MainActivity.kt`) writes the file to the app's cache
//! folder and opens Android's share sheet on it through the app's `FileProvider`, so a shared card never lands in
//! the gallery and a failed write leaves nothing behind.

use jni::objects::{JString, JValue};
use timtapper_android::{JniError, with_activity};

use crate::{Delivery, ShareError, SharedFile, failed};

pub fn share(file: &SharedFile<'_>) -> Result<Delivery, ShareError> {
    let refusal = with_activity(|env, activity| {
        let name = env.new_string(file.name)?;
        let mime = env.new_string(file.mime)?;
        let bytes = env.byte_array_from_slice(file.bytes)?;
        let answer = env
            .call_method(
                activity,
                "shareFile",
                "(Ljava/lang/String;Ljava/lang/String;[B)Ljava/lang/String;",
                &[JValue::Object(&name), JValue::Object(&mime), JValue::Object(&bytes)],
            )?
            .l()?;
        if answer.is_null() {
            return Ok(None);
        }
        let answer = JString::from(answer);
        let refusal: String = env.get_string(&answer)?.into();
        Ok::<_, JniError>(Some(refusal))
    })
    .map_err(|e| failed(file, e))?;
    match refusal {
        None => Ok(Delivery::Shared),
        Some(why) => Err(failed(file, why)),
    }
}
