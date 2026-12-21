/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:43:43.616734
+ Revised: 	2026/12/21 17:09:44.053006
*/

//! The Start-menu shortcut that carries the app id. Windows shows a toast only for an app id a Start-menu shortcut
//! names (without one the toast fails with "Element not found"), and Inno Setup can't set that property. So the app
//! keeps `Timtapper.lnk` in the user's Programs folder: the installer's own shortcut is the same file (per-user install,
//! the default), and a portable build gets one written on its first toast. It targets the running program and carries
//! the id; it is rewritten each time it is needed, so an installer's upgrade that replaces it is put right.

use std::path::{Path, PathBuf};

use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_ID;
use windows::Win32::System::Com::StructuredStorage::{PROPVARIANT, PropVariantClear};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemAlloc, IPersistFile,
};
use windows::Win32::System::Variant::VT_LPWSTR;
use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};
use windows::core::{HRESULT, HSTRING, Interface, PWSTR};

use crate::NotifyError;

/// The COM status meaning COM was already started in another mode: it is usable, so it is not a failure.
const RPC_E_CHANGED_MODE: HRESULT = HRESULT(0x8001_0106_u32.cast_signed());

/// Writes the shortcut `name` (in the user's Programs folder) for the running program, carrying `app_id`.
///
/// # Errors
/// [`NotifyError::Failed`] when the program's path, the Programs folder, COM or the shortcut can't be written.
pub fn ensure(app_id: &str, name: &str) -> Result<(), NotifyError> {
    let exe = std::env::current_exe().map_err(|error| NotifyError::Failed(format!("the program's path: {error}")))?;
    let link = programs_folder()?.join(format!("{name}.lnk"));
    initialise_com()?;
    write_link(&link, &exe, app_id)
}

/// The user's Start-menu Programs folder (`%APPDATA%\Microsoft\Windows\Start Menu\Programs`), created when missing.
fn programs_folder() -> Result<PathBuf, NotifyError> {
    let appdata =
        std::env::var_os("APPDATA").ok_or_else(|| NotifyError::Failed("the APPDATA folder is not set".to_owned()))?;
    let folder = PathBuf::from(appdata)
        .join("Microsoft")
        .join("Windows")
        .join("Start Menu")
        .join("Programs");
    std::fs::create_dir_all(&folder)
        .map_err(|error| NotifyError::Failed(format!("the Start menu's Programs folder: {error}")))?;
    Ok(folder)
}

#[expect(
    unsafe_code,
    reason = "COM is started on this thread once; the status says whether it was"
)]
fn initialise_com() -> Result<(), NotifyError> {
    // SAFETY: no pointers are passed; COM is initialised in the apartment model the app already uses.
    let status = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    if status.is_ok() || status == RPC_E_CHANGED_MODE {
        Ok(())
    } else {
        Err(NotifyError::Failed(format!("COM could not start ({})", status.0)))
    }
}

/// Creates or rewrites the shortcut at `link`: its target is `exe`, its app id is `app_id`.
fn write_link(link: &Path, exe: &Path, app_id: &str) -> Result<(), NotifyError> {
    let shell_link = create_link()?;
    set_target(&shell_link, exe)?;
    let store: IPropertyStore = shell_link.cast().map_err(|error| fail(&error))?;
    set_app_id(&store, app_id)?;
    let file: IPersistFile = shell_link.cast().map_err(|error| fail(&error))?;
    save(&file, link)
}

#[expect(
    unsafe_code,
    reason = "sets the target of the shell's own shortcut object; no pointers are kept"
)]
fn set_target(shell_link: &IShellLinkW, exe: &Path) -> Result<(), NotifyError> {
    // SAFETY: the target is a NUL-terminated string built for the call and copied by the shell.
    unsafe { shell_link.SetPath(&HSTRING::from(exe.as_os_str())) }.map_err(|error| fail(&error))
}

#[expect(unsafe_code, reason = "saves the shell's own shortcut object to the file it names")]
fn save(file: &IPersistFile, link: &Path) -> Result<(), NotifyError> {
    // SAFETY: the file name is a NUL-terminated string built for the call; `true` replaces the file.
    unsafe { file.Save(&HSTRING::from(link.as_os_str()), true) }.map_err(|error| fail(&error))
}

#[expect(
    unsafe_code,
    reason = "creates the shell's own shortcut object; no pointers are passed"
)]
fn create_link() -> Result<IShellLinkW, NotifyError> {
    // SAFETY: the class id is the shell's, and the object is returned owned by the wrapper.
    unsafe { CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER) }.map_err(|error| fail(&error))
}

/// Sets the shortcut's app id property and commits it; the property value is freed on every path.
fn set_app_id(store: &IPropertyStore, app_id: &str) -> Result<(), NotifyError> {
    let mut value = initial_value(app_id)?;
    let outcome = commit_value(store, &value);
    clear_value(&mut value);
    outcome
}

#[expect(
    unsafe_code,
    reason = "builds the VT_LPWSTR property value the shell reads, in memory the shell can free"
)]
fn initial_value(app_id: &str) -> Result<PROPVARIANT, NotifyError> {
    let wide: Vec<u16> = app_id.encode_utf16().chain(std::iter::once(0)).collect();
    // SAFETY: the block is `wide`'s size; it is allocated with the COM task allocator, which `PropVariantClear` frees.
    let block = unsafe { CoTaskMemAlloc(wide.len() * std::mem::size_of::<u16>()) }.cast::<u16>();
    if block.is_null() {
        return Err(NotifyError::Failed("out of memory for the app id".to_owned()));
    }
    // SAFETY: `block` holds `wide.len()` units (allocated above) and `wide` is that many units long.
    unsafe { std::ptr::copy_nonoverlapping(wide.as_ptr(), block, wide.len()) };
    let mut value = PROPVARIANT::default();
    let slot = &mut value.Anonymous;
    // SAFETY: the value is a fresh zeroed VARIANT, so writing its string arm is the only live member.
    unsafe {
        let inner = &mut *slot.Anonymous;
        inner.vt = VT_LPWSTR;
        inner.Anonymous.pwszVal = PWSTR(block);
    }
    Ok(value)
}

#[expect(
    unsafe_code,
    reason = "writes the property the shell reads, then commits it; `value` lives for the calls"
)]
fn commit_value(store: &IPropertyStore, value: &PROPVARIANT) -> Result<(), NotifyError> {
    // SAFETY: the key is the shell's constant and `value` is a valid property value for the duration of the call.
    unsafe { store.SetValue(&PKEY_AppUserModel_ID, value) }.map_err(|error| fail(&error))?;
    // SAFETY: the store is the shortcut's own property store.
    unsafe { store.Commit() }.map_err(|error| fail(&error))
}

#[expect(unsafe_code, reason = "frees the property value `initial_value` allocated")]
fn clear_value(value: &mut PROPVARIANT) {
    // SAFETY: `value` was built by `initial_value` and is not used after this call.
    if let Err(error) = unsafe { PropVariantClear(value) } {
        tracing::warn!(code = error.code().0, "a shortcut property value was not freed");
    }
}

fn fail(error: &windows::core::Error) -> NotifyError {
    NotifyError::Failed(error.message())
}

/// Removes the shortcut `name` from the user's Programs folder (the test's clean-up; a missing one is not an error).
pub fn remove(name: &str) -> Result<(), NotifyError> {
    let link = programs_folder()?.join(format!("{name}.lnk"));
    match std::fs::remove_file(&link) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(NotifyError::Failed(format!(
            "the shortcut could not be removed: {error}"
        ))),
    }
}
