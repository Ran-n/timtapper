/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:43:41.963345
+ Revised: 	2026/12/21 17:09:44.128433
*/

//! Windows: a toast through `WinRT`, under the app id that the Start-menu shortcut carries (`shortcut.rs`).

use windows::Data::Xml::Dom::XmlDocument;
use windows::UI::Notifications::{NotificationSetting, ToastNotification, ToastNotificationManager, ToastNotifier};
use windows::core::HSTRING;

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
    let setting = notifier.Setting().map_err(|error| fail(&error))?;
    if setting == NotificationSetting::Enabled {
        Ok(())
    } else {
        Err(NotifyError::Failed(format!(
            "Windows has notifications off for the app ({setting:?})"
        )))
    }
}

fn fail(error: &windows::core::Error) -> NotifyError {
    NotifyError::Failed(error.message())
}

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
    use super::{escape, toast_xml};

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
