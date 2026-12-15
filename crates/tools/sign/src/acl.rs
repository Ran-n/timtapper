/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 11:16:46.238020
+ Revised: 	2026/12/15 11:36:58.814094
*/

//! The owner-only access list of the secret key file on Windows. Unix gives the file its mode when it is created;
//! Windows has no such mode, so the file gets a protected discretionary access list (inheritance off) that grants
//! full access to its owner and nobody else. It is set before the key is written, while the file is still empty.

#![expect(
    unsafe_code,
    reason = "the Windows access-list API is C; every call states the pointers it relies on in a SAFETY comment"
)]

use std::path::Path;

use windows_sys::Win32::Foundation::{ERROR_SUCCESS, LocalFree};
use windows_sys::Win32::Security::Authorization::{
    ConvertSecurityDescriptorToStringSecurityDescriptorW, ConvertStringSecurityDescriptorToSecurityDescriptorW,
    GetNamedSecurityInfoW, SDDL_REVISION_1, SE_FILE_OBJECT, SetNamedSecurityInfoW,
};
use windows_sys::Win32::Security::{
    ACL, DACL_SECURITY_INFORMATION, GetSecurityDescriptorDacl, PROTECTED_DACL_SECURITY_INFORMATION,
    PSECURITY_DESCRIPTOR,
};

/// The access list: protected (no inherited entries), full access for the owner only.
const OWNER_ONLY: &str = "D:P(A;;FA;;;OW)";

/// Gives `path` the owner-only access list.
///
/// # Errors
/// A message naming the Windows error, when the list can't be built or set.
pub fn set_owner_only(path: &Path) -> Result<(), String> {
    let mut descriptor: PSECURITY_DESCRIPTOR = std::ptr::null_mut();
    let sddl = wide(OWNER_ONLY);
    // SAFETY: the SDDL text is NUL-terminated and lives for the call; the descriptor is freed below
    let built = unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            sddl.as_ptr(),
            SDDL_REVISION_1,
            &raw mut descriptor,
            std::ptr::null_mut(),
        )
    };
    if built == 0 {
        return Err(last_error("the owner-only list couldn't be built"));
    }
    let outcome = apply(path, descriptor);
    // SAFETY: the descriptor came from ConvertStringSecurityDescriptorToSecurityDescriptorW, freed once
    unsafe { LocalFree(descriptor.cast()) };
    outcome
}

/// Sets the access list of `path` to the DACL in `descriptor`.
fn apply(path: &Path, descriptor: PSECURITY_DESCRIPTOR) -> Result<(), String> {
    let mut present = 0;
    let mut defaulted = 0;
    let mut dacl: *mut ACL = std::ptr::null_mut();
    // SAFETY: descriptor is valid (built above); the out pointers are locals
    let got = unsafe { GetSecurityDescriptorDacl(descriptor, &raw mut present, &raw mut dacl, &raw mut defaulted) };
    if got == 0 || present == 0 {
        return Err(last_error("the owner-only list has no access entries"));
    }
    let name = wide(&path.display().to_string());
    // SAFETY: name is NUL-terminated and the DACL lives in descriptor, which outlives the call
    let set = unsafe {
        SetNamedSecurityInfoW(
            name.as_ptr(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION | PROTECTED_DACL_SECURITY_INFORMATION,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            dacl,
            std::ptr::null_mut(),
        )
    };
    if set == ERROR_SUCCESS {
        Ok(())
    } else {
        Err(format!(
            "{} couldn't be given its access list (error {set})",
            path.display()
        ))
    }
}

/// The access list of `path` as SDDL text (`D:P(A;;FA;;;...)`); a test reads back what was set.
///
/// # Errors
/// A message naming the Windows error, when it can't be read.
pub fn dacl_text(path: &Path) -> Result<String, String> {
    let name = wide(&path.display().to_string());
    let mut descriptor: PSECURITY_DESCRIPTOR = std::ptr::null_mut();
    // SAFETY: name is NUL-terminated; the descriptor it returns is freed below
    let read = unsafe {
        GetNamedSecurityInfoW(
            name.as_ptr(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &raw mut descriptor,
        )
    };
    if read != ERROR_SUCCESS {
        return Err(format!("{} couldn't be read (error {read})", path.display()));
    }
    let mut text = std::ptr::null_mut();
    // SAFETY: descriptor is valid until freed below; the text is allocated by the API and freed below
    let converted = unsafe {
        ConvertSecurityDescriptorToStringSecurityDescriptorW(
            descriptor,
            SDDL_REVISION_1,
            DACL_SECURITY_INFORMATION,
            &raw mut text,
            std::ptr::null_mut(),
        )
    };
    let result = if converted == 0 {
        Err(last_error("the access list couldn't be converted"))
    } else {
        // SAFETY: text is a NUL-terminated UTF-16 string the API allocated
        Ok(unsafe { wide_to_string(text) })
    };
    // SAFETY: both were allocated by the API above and are freed once
    unsafe {
        LocalFree(descriptor.cast());
        LocalFree(text.cast());
    }
    result
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

/// # Safety
/// `text` points to a NUL-terminated UTF-16 string that lives as long as the call.
unsafe fn wide_to_string(text: *const u16) -> String {
    let mut len = 0;
    // SAFETY: the string is NUL-terminated, so the reads stop at its end
    while unsafe { *text.add(len) } != 0 {
        len += 1;
    }
    // SAFETY: len UTF-16 units from text are inside the string
    String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(text, len) })
}

fn last_error(what: &str) -> String {
    let error = std::io::Error::last_os_error();
    format!("{what}: {error}")
}
