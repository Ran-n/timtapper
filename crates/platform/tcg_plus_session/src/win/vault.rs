/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:58:01.250566
+ Revised: 	2026/12/21 14:43:18.187087
*/

//! Windows Credential Manager: one generic credential per secret, under the target `timtapper/<name>`, kept for this
//! user on this computer. The blob is the secret's UTF-8 bytes; nothing else is stored.

use std::iter::once;
use std::ptr::null_mut;

use windows_sys::Win32::Foundation::{ERROR_NOT_FOUND, FILETIME};
use windows_sys::Win32::Security::Credentials::{
    CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC, CREDENTIALW, CredDeleteW, CredFree, CredReadW, CredWriteW,
};

use crate::error::VaultError;

const PREFIX: &str = "timtapper/";

/// The NUL-terminated wide target name of the secret `name`.
fn target(name: &str) -> Vec<u16> {
    format!("{PREFIX}{name}").encode_utf16().chain(once(0)).collect()
}

fn last_error(what: &str) -> VaultError {
    VaultError::Store(format!("{what}: {}", std::io::Error::last_os_error()))
}

fn is_not_found() -> bool {
    std::io::Error::last_os_error().raw_os_error() == Some(ERROR_NOT_FOUND.cast_signed())
}

/// The stored secret, or `None` when there is none.
pub(crate) fn load(name: &str) -> Result<Option<String>, VaultError> {
    let target = target(name);
    let mut found: *mut CREDENTIALW = null_mut();
    #[expect(
        unsafe_code,
        reason = "CredReadW reads the named credential into a buffer it allocates"
    )]
    let read = unsafe { CredReadW(target.as_ptr(), CRED_TYPE_GENERIC, 0, &raw mut found) };
    if read == 0 {
        return if is_not_found() {
            Ok(None)
        } else {
            Err(last_error("could not read the secret"))
        };
    }
    let secret = blob_text(found);
    #[expect(unsafe_code, reason = "the buffer CredReadW allocated is freed exactly once, here")]
    unsafe {
        CredFree(found.cast());
    };
    secret.map(Some)
}

/// The text of the credential at `found`, copied out before the buffer is freed.
fn blob_text(found: *const CREDENTIALW) -> Result<String, VaultError> {
    #[expect(
        unsafe_code,
        reason = "found points at the credential CredReadW returned, freed only after this copy"
    )]
    let bytes = unsafe {
        let credential = &*found;
        let len = credential.CredentialBlobSize as usize;
        if len == 0 {
            Vec::new()
        } else {
            std::slice::from_raw_parts(credential.CredentialBlob, len).to_vec()
        }
    };
    String::from_utf8(bytes).map_err(|_| VaultError::Store("the stored secret isn't text".to_owned()))
}

/// Stores `value` as the secret `name`, replacing any stored one.
pub(crate) fn save(name: &str, value: &str) -> Result<(), VaultError> {
    let target = target(name);
    let mut blob = value.as_bytes().to_vec();
    let size = u32::try_from(blob.len()).map_err(|_| VaultError::Store("the secret is too long".to_owned()))?;
    let credential = CREDENTIALW {
        Flags: 0,
        Type: CRED_TYPE_GENERIC,
        TargetName: target.as_ptr().cast_mut(),
        Comment: null_mut(),
        LastWritten: FILETIME {
            dwLowDateTime: 0,
            dwHighDateTime: 0,
        },
        CredentialBlobSize: size,
        CredentialBlob: blob.as_mut_ptr(),
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        AttributeCount: 0,
        Attributes: null_mut(),
        TargetAlias: null_mut(),
        UserName: null_mut(),
    };
    #[expect(
        unsafe_code,
        reason = "CredWriteW reads the credential and its buffers, which live through the call"
    )]
    let written = unsafe { CredWriteW(&raw const credential, 0) };
    if written == 0 {
        return Err(last_error("could not save the secret"));
    }
    Ok(())
}

/// Removes the secret `name`; none stored is not an error.
pub(crate) fn forget(name: &str) -> Result<(), VaultError> {
    let target = target(name);
    #[expect(
        unsafe_code,
        reason = "CredDeleteW reads the NUL-terminated target name, which lives through the call"
    )]
    let deleted = unsafe { CredDeleteW(target.as_ptr(), CRED_TYPE_GENERIC, 0) };
    if deleted == 0 && !is_not_found() {
        return Err(last_error("could not remove the secret"));
    }
    Ok(())
}
