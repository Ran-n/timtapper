/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:43:47.531463
+ Revised: 	2026/12/21 17:09:43.879785
*/

//! Platforms with no system notifications (the web): every call says so, and the access is off.

use crate::NotifyError;
use crate::policy::{Access, Identity};

/// Not available here.
pub fn show(_identity: Identity, _channel: &str, _title: &str, _body: &str) -> Result<(), NotifyError> {
    Err(NotifyError::Unsupported)
}

/// Off: nothing can be shown here.
#[must_use]
pub const fn access() -> Access {
    Access::Off
}

/// Nothing to ask for here.
pub fn request_permission() -> Result<(), NotifyError> {
    Err(NotifyError::Unsupported)
}
