/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:43:41.963345
+ Revised: 	2026/12/23 01:42:05.950124
*/

//! Windows: a toast through `WinRT`, under the app id that the Start-menu shortcut carries (`shortcut.rs`).

use windows::Data::Xml::Dom::XmlDocument;
use windows::UI::Notifications::{NotificationSetting, ToastNotification, ToastNotificationManager, ToastNotifier};
use windows::core::{HRESULT, HSTRING};

use crate::NotifyError;
use crate::policy::{Access, Identity};
use crate::shortcut;

/// Sends a toast for `identity`, titled `title` with `body`. The channel is not used on Windows.
pub fn show(identity: Identity, _channel: &str, title: &str, body: &str) -> Result<(), NotifyError> {
    let app_id = identity.windows_app_id();
    shortcut::ensure(app_id, identity.shortcut_name())?;
    let notifier =
        ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(app_id)).map_err(|error| fail(&error))?;
    ensure_enabled(&notifier)?;
    let document = XmlDocument::new().map_err(|error| fail(&error))?;
    document
        .LoadXml(&HSTRING::from(toast_xml(title, body)))
        .map_err(|error| fail(&error))?;
    let toast = ToastNotification::CreateToastNotification(&document).map_err(|error| fail(&error))?;
    if identity.suppress_popup() {
        toast.SetSuppressPopup(true).map_err(|error| fail(&error))?;
    }
    notifier.Show(&toast).map_err(|error| fail(&error))
}

/// Windows has no permission to ask for (its toasts are allowed unless the person switched them off, which
/// [`show`] reports as a failure), so the access is allowed.
#[must_use]
pub const fn access() -> Access {
    Access::Allowed
}

/// Windows has no permission to ask for (the access is never `Ask` here, so the port never asks).
pub fn request_permission() -> Result<(), NotifyError> {
    Err(NotifyError::Unsupported)
}

/// Removes the identity's toasts from the Windows history and its shortcut (the tests' clean-up).
pub fn clear(identity: Identity) -> Result<(), NotifyError> {
    ToastNotificationManager::History()
        .and_then(|history| history.ClearWithId(&HSTRING::from(identity.windows_app_id())))
        .map_err(|error| fail(&error))?;
    shortcut::remove(identity.shortcut_name())
}

/// Fails when Windows has the app's toasts off, so the caller reports it instead of a toast that never shows.
fn ensure_enabled(notifier: &ToastNotifier) -> Result<(), NotifyError> {
    check_setting(notifier.Setting())
}

/// The decision on the platform's answer about the app's notifications. `NOT_REGISTERED_YET` means Windows has no
/// record of the app id until its first toast is accepted (`Show` registers it), so that is not a refusal: `Show`
/// decides, and a refused toast is reported there. Any other error, or a setting other than enabled, fails.
fn check_setting(outcome: Result<NotificationSetting, windows::core::Error>) -> Result<(), NotifyError> {
    match outcome {
        Ok(NotificationSetting::Enabled) => Ok(()),
        Ok(setting) => Err(NotifyError::Failed(format!(
            "Windows has notifications off for the app ({setting:?})"
        ))),
        Err(error) if error.code() == NOT_REGISTERED_YET => {
            tracing::debug!("the app id is not registered yet; its first toast registers it");
            Ok(())
        }
        Err(error) => Err(fail(&error)),
    }
}

fn fail(error: &windows::core::Error) -> NotifyError {
    NotifyError::Failed(error.message())
}

/// The COM status Windows gives for an app id it has no record of ("Element not found"), before its first toast.
const NOT_REGISTERED_YET: HRESULT = HRESULT(0x8007_0490_u32.cast_signed());

/// The toast's XML: one visual with the title and the body, each escaped.
#[must_use]
pub fn toast_xml(title: &str, body: &str) -> String {
    format!(
        "<toast><visual><binding template=\"ToastGeneric\"><text>{}</text><text>{}</text></binding></visual></toast>",
        escape(title),
        escape(body)
    )
}

/// The text with the XML's special characters escaped (`&`, `<`, `>`, quotes), so a name can't break the markup.
#[must_use]
pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            other => out.push(other),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use windows::UI::Notifications::NotificationSetting;

    use windows::core::{Error, HRESULT};

    use super::{NOT_REGISTERED_YET, check_setting, escape, toast_xml};
    use crate::NotifyError;

    #[test]
    fn an_app_id_not_yet_registered_is_not_refused() {
        assert!(check_setting(Ok(NotificationSetting::Enabled)).is_ok());
        assert!(check_setting(Err(Error::from_hresult(NOT_REGISTERED_YET))).is_ok());
    }

    #[test]
    fn notifications_switched_off_or_another_failure_are_refused() {
        assert!(matches!(
            check_setting(Ok(NotificationSetting::DisabledForApplication)),
            Err(NotifyError::Failed(_))
        ));
        let refused = Error::from_hresult(HRESULT(0x8000_4005_u32.cast_signed()));
        assert!(matches!(check_setting(Err(refused)), Err(NotifyError::Failed(_))));
    }

    #[test]
    fn markup_characters_in_a_name_are_escaped() {
        assert_eq!(
            escape("A & B <c> \"d\" 'e'"),
            "A &amp; B &lt;c&gt; &quot;d&quot; &apos;e&apos;"
        );
    }

    #[test]
    fn the_toast_has_the_title_then_the_body() {
        let xml = toast_xml("Round 3", "table 12 vs. Ana & Luis");
        assert!(
            xml.contains("<text>Round 3</text><text>table 12 vs. Ana &amp; Luis</text>"),
            "{xml}"
        );
    }
}
