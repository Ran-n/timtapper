/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 11:16:46.238020
+ Revised: 	2026/12/15 20:07:21.449595
*/

//! The owner-only access list of the secret key file on Windows. Unix gives the file its mode when it is created;
//! Windows has no such mode, so the file is created with a protected discretionary access list (inheritance off)
//! that grants full access to the current user and nobody else. The list is given at creation, so the file is never
//! readable by anyone else, not even for the moment between its creation and a later tightening.

#![expect(
    unsafe_code,
    reason = "the Windows access-list and token APIs are C; every call states the pointers it relies on in a SAFETY comment"
)]

use std::fs::File;
use std::os::windows::io::FromRawHandle;
use std::path::Path;

use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_SUCCESS, GENERIC_WRITE, HANDLE, INVALID_HANDLE_VALUE, LocalFree,
};
use windows_sys::Win32::Security::Authorization::{
    ConvertSecurityDescriptorToStringSecurityDescriptorW, ConvertSidToStringSidW,
    ConvertStringSecurityDescriptorToSecurityDescriptorW, GetNamedSecurityInfoW, SDDL_REVISION_1, SE_FILE_OBJECT,
};
use windows_sys::Win32::Security::{
    DACL_SECURITY_INFORMATION, GetTokenInformation, OWNER_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, PSID,
    SECURITY_ATTRIBUTES, TOKEN_QUERY, TOKEN_USER, TokenUser,
};
use windows_sys::Win32::Storage::FileSystem::{CREATE_NEW, CreateFileW, FILE_ATTRIBUTE_NORMAL};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

/// The current user's SID as text (`S-1-5-21-…`).
///
/// # Errors
/// A message naming the Windows error, when the process token can't be read.
pub fn user_sid_text() -> Result<String, String> {
    let mut token: HANDLE = std::ptr::null_mut();
    // SAFETY: the current process's own token, closed below
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &raw mut token) } == 0 {
        return Err(last_error("the process token couldn't be opened"));
    }
    let sid = token_user_sid(token);
    // SAFETY: opened above, closed once
    unsafe { CloseHandle(token) };
    sid
}

/// The SID of the user `token` belongs to, as text.
fn token_user_sid(token: HANDLE) -> Result<String, String> {
    let mut needed = 0;
    // SAFETY: a null buffer of length 0 asks only for the size
    unsafe { GetTokenInformation(token, TokenUser, std::ptr::null_mut(), 0, &raw mut needed) };
    // u64 storage keeps the TOKEN_USER the API writes aligned
    let mut buffer = vec![0u64; (needed as usize).div_ceil(size_of::<u64>())];
    // SAFETY: the buffer holds `needed` bytes, as the call is told
    if unsafe { GetTokenInformation(token, TokenUser, buffer.as_mut_ptr().cast(), needed, &raw mut needed) } == 0 {
        return Err(last_error("the user of the process couldn't be read"));
    }
    // SAFETY: the API wrote a TOKEN_USER at the start of the buffer, which lives until the end of this function
    let user = unsafe { &*buffer.as_ptr().cast::<TOKEN_USER>() };
    let mut text = std::ptr::null_mut();
    // SAFETY: user.User.Sid points into `buffer`, alive here; the text is allocated by the API and freed below
    if unsafe { ConvertSidToStringSidW(user.User.Sid, &raw mut text) } == 0 {
        return Err(last_error("the user's SID couldn't be written as text"));
    }
    // SAFETY: text is a NUL-terminated UTF-16 string the API allocated
    let sid = unsafe { wide_to_string(text) };
    // SAFETY: allocated by the API above, freed once
    unsafe { LocalFree(text.cast()) };
    Ok(sid)
}

/// Creates `path`, which must not exist, with the owner-only access list from its first byte: full access for the
/// current user, who is also the owner (named explicitly, as an elevated token's default owner is Administrators).
///
/// # Errors
/// A message naming the Windows error, when the list can't be built or the file can't be created.
pub fn create_owner_only(path: &Path) -> Result<File, String> {
    let sid = user_sid_text()?;
    let descriptor = descriptor_from(&format!("O:{sid}D:P(A;;FA;;;{sid})"))?;
    let attributes = SECURITY_ATTRIBUTES {
        nLength: u32::try_from(size_of::<SECURITY_ATTRIBUTES>()).unwrap_or(u32::MAX),
        lpSecurityDescriptor: descriptor,
        bInheritHandle: 0,
    };
    let name = wide(&path.display().to_string());
    // SAFETY: name is NUL-terminated; attributes and the descriptor it points to live through the call; CREATE_NEW
    // never opens an existing file
    let handle = unsafe {
        CreateFileW(
            name.as_ptr(),
            GENERIC_WRITE,
            0,
            &raw const attributes,
            CREATE_NEW,
            FILE_ATTRIBUTE_NORMAL,
            std::ptr::null_mut(),
        )
    };
    let file = if handle == INVALID_HANDLE_VALUE {
        Err(last_error(&format!("{} couldn't be created", path.display())))
    } else {
        // SAFETY: a fresh handle this call created, now owned by the File alone
        Ok(unsafe { File::from_raw_handle(handle) })
    };
    // SAFETY: from ConvertStringSecurityDescriptorToSecurityDescriptorW, freed once and not used after the create
    unsafe { LocalFree(descriptor.cast()) };
    file
}

/// The security descriptor the SDDL text describes; the caller frees it with `LocalFree`.
fn descriptor_from(sddl: &str) -> Result<PSECURITY_DESCRIPTOR, String> {
    let mut descriptor: PSECURITY_DESCRIPTOR = std::ptr::null_mut();
    let text = wide(sddl);
    // SAFETY: the SDDL text is NUL-terminated and lives for the call; the descriptor is written through the pointer
    let built = unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            text.as_ptr(),
            SDDL_REVISION_1,
            &raw mut descriptor,
            std::ptr::null_mut(),
        )
    };
    if built == 0 {
        return Err(last_error("the owner-only list couldn't be built"));
    }
    Ok(descriptor)
}

/// The owner of `path` as a SID in text (`S-1-…`).
///
/// # Errors
/// A message naming the Windows error, when it can't be read.
pub fn owner_text(path: &Path) -> Result<String, String> {
    let name = wide(&path.display().to_string());
    let mut descriptor: PSECURITY_DESCRIPTOR = std::ptr::null_mut();
    let mut owner: PSID = std::ptr::null_mut();
    // SAFETY: name is NUL-terminated; the descriptor the API returns is freed below; the owner points into it
    let read = unsafe {
        GetNamedSecurityInfoW(
            name.as_ptr(),
            SE_FILE_OBJECT,
            OWNER_SECURITY_INFORMATION,
            &raw mut owner,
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
    // SAFETY: owner is valid until the descriptor is freed below; the text is allocated by the API
    let converted = unsafe { ConvertSidToStringSidW(owner, &raw mut text) };
    let result = if converted == 0 {
        Err(last_error("the owner couldn't be converted"))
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

/// The access list of `path` as SDDL text (`D:P(A;;FA;;;...)`); a test reads back what was set.
///
/// # Errors
/// A message naming the Windows error, when it can't be read.
pub fn dacl_text(path: &Path) -> Result<String, String> {
    let descriptor = read_descriptor(path, DACL_SECURITY_INFORMATION)?;
    let result = sddl_text(descriptor, DACL_SECURITY_INFORMATION);
    // SAFETY: the descriptor was allocated by the API in read_descriptor and is freed once
    unsafe { LocalFree(descriptor.cast()) };
    result
}

/// The security descriptor of `path`'s `info` part, as the API allocates it; the caller frees it.
///
/// # Errors
/// A message naming the Windows error, when it can't be read.
fn read_descriptor(path: &Path, info: u32) -> Result<PSECURITY_DESCRIPTOR, String> {
    let name = wide(&path.display().to_string());
    let mut descriptor: PSECURITY_DESCRIPTOR = std::ptr::null_mut();
    // SAFETY: name is NUL-terminated; the descriptor it returns is freed by the caller
    let read = unsafe {
        GetNamedSecurityInfoW(
            name.as_ptr(),
            SE_FILE_OBJECT,
            info,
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
    Ok(descriptor)
}

/// The `info` part of `descriptor` as SDDL text. The text the API allocates is freed here; `descriptor` is not.
fn sddl_text(descriptor: PSECURITY_DESCRIPTOR, info: u32) -> Result<String, String> {
    let mut text = std::ptr::null_mut();
    // SAFETY: descriptor is valid for the call; the text is allocated by the API and freed below
    let converted = unsafe {
        ConvertSecurityDescriptorToStringSecurityDescriptorW(
            descriptor,
            SDDL_REVISION_1,
            info,
            &raw mut text,
            std::ptr::null_mut(),
        )
    };
    if converted == 0 {
        return Err(last_error("the access list couldn't be converted"));
    }
    // SAFETY: text is a NUL-terminated UTF-16 string the API allocated, freed once here
    let result = Ok(unsafe { wide_to_string(text) });
    unsafe { LocalFree(text.cast()) };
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
