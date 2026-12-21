/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:43:40.992789
+ Revised: 	2026/12/21 17:09:43.979793
*/

//! The decisions that need no platform: whether notices can go out, and which app id a Windows toast uses.

/// Whether the system lets the app show a notification now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    /// Notifications can be shown.
    Allowed,
    /// The permission is not granted yet; asking for it is the next step.
    Ask,
    /// The permission is there, but the system has the app's notifications turned off.
    Off,
}

/// Whether the app holds the permission to show notifications (`Granted` where no permission is needed).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Permission {
    /// Granted, or not needed on this platform.
    Granted,
    /// Not granted yet.
    Missing,
}

/// Whether the system has the app's notifications switched on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Switch {
    /// Switched on in the system settings.
    On,
    /// Switched off in the system settings.
    Off,
}

/// Decides the access from the two facts a platform reads.
#[must_use]
pub const fn access_from(permission: Permission, switch: Switch) -> Access {
    match (permission, switch) {
        (Permission::Missing, _) => Access::Ask,
        (Permission::Granted, Switch::Off) => Access::Off,
        (Permission::Granted, Switch::On) => Access::Allowed,
    }
}

/// Whose notification it is: the app's own, or a test's (its own app id, so it never reads as the app's).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Identity {
    /// The app's notifications.
    Timtapper,
    /// A test's notifications: a separate app id, with popups suppressed.
    Test,
}

impl Identity {
    /// The Windows app id the toast is sent under. The app's id is the one the Start menu groups it by.
    #[cfg(windows)]
    #[must_use]
    pub const fn windows_app_id(self) -> &'static str {
        match self {
            Self::Timtapper => "Breren.Timtapper",
            Self::Test => "Breren.Timtapper.Test",
        }
    }

    /// The Start-menu shortcut's name (without `.lnk`) that carries the app id.
    #[cfg(windows)]
    #[must_use]
    pub const fn shortcut_name(self) -> &'static str {
        match self {
            Self::Timtapper => "Timtapper",
            Self::Test => "Timtapper test",
        }
    }

    /// Whether the toast's popup is suppressed (a test's toast goes to the history only).
    #[cfg(windows)]
    #[must_use]
    pub const fn suppress_popup(self) -> bool {
        matches!(self, Self::Test)
    }
}

#[cfg(test)]
mod tests {
    use super::{Access, Permission, Switch, access_from};

    #[test]
    fn a_missing_permission_asks_whatever_the_system_setting() {
        assert_eq!(access_from(Permission::Missing, Switch::On), Access::Ask);
        assert_eq!(access_from(Permission::Missing, Switch::Off), Access::Ask);
    }

    #[test]
    fn a_granted_permission_with_notifications_off_says_so() {
        assert_eq!(access_from(Permission::Granted, Switch::Off), Access::Off);
    }

    #[test]
    fn a_granted_permission_with_notifications_on_is_allowed() {
        assert_eq!(access_from(Permission::Granted, Switch::On), Access::Allowed);
    }
}
