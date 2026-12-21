/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:57:52.843211
+ Revised: 	2026/12/21 14:43:17.755115
*/

//! The platform's secret store, behind [`crate::vault::TokenVault`]: the one place the target is chosen.

#[cfg(windows)]
pub(crate) use crate::win::vault::{forget, load, save};

#[cfg(target_os = "android")]
pub(crate) use crate::android::vault::{forget, load, save};

#[cfg(not(any(windows, target_os = "android")))]
use crate::error::VaultError;

#[cfg(not(any(windows, target_os = "android")))]
pub(crate) fn load(_name: &str) -> Result<Option<String>, VaultError> {
    Err(VaultError::Unsupported)
}

#[cfg(not(any(windows, target_os = "android")))]
pub(crate) fn save(_name: &str, _value: &str) -> Result<(), VaultError> {
    Err(VaultError::Unsupported)
}

#[cfg(not(any(windows, target_os = "android")))]
pub(crate) fn forget(_name: &str) -> Result<(), VaultError> {
    Err(VaultError::Unsupported)
}
