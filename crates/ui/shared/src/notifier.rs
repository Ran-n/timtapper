/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:45.842180
+ Revised: 	2026/12/15 15:01:56.001860
*/

//! Short notices at the bottom of the screen (the Python app's (1.5.0) `ui/widgets.py`'s `make_notifier`): a floating
//! bar in the main text colour, or in the error colour for a failure, gone after four seconds. Any component posts one
//! through [`Notifier`]; the shell shows the latest with [`Notices`].

use dioxus::prelude::*;

/// What a notice reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeKind {
    /// Something done.
    Info,
    /// A failure.
    Error,
}

/// One notice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    /// Counts up, so the same text posted twice still shows again.
    pub id: u64,
    /// What it says.
    pub text: String,
    /// Information or a failure.
    pub kind: NoticeKind,
}

/// Posts notices. Provided once by the shell; read with [`use_notifier`].
#[derive(Clone, Copy, PartialEq)]
pub struct Notifier {
    latest: Signal<Option<Notice>>,
}

impl Notifier {
    /// A notifier with nothing to show.
    #[must_use]
    pub fn new() -> Self {
        Self {
            latest: Signal::new(None),
        }
    }

    /// Shows `text` as information.
    pub fn info(self, text: impl Into<String>) {
        self.post(text.into(), NoticeKind::Info);
    }

    /// Shows `text` as a failure.
    pub fn error(self, text: impl Into<String>) {
        self.post(text.into(), NoticeKind::Error);
    }

    fn post(mut self, text: String, kind: NoticeKind) {
        let id = self.latest.peek().as_ref().map_or(1, |n| n.id + 1);
        self.latest.set(Some(Notice { id, text, kind }));
    }

    /// The notice on screen, if any.
    #[must_use]
    pub fn latest(&self) -> Option<Notice> {
        (self.latest)()
    }
}

impl Default for Notifier {
    fn default() -> Self {
        Self::new()
    }
}

/// The app's [`Notifier`].
///
/// # Panics
/// Outside the shell, which provides it.
#[must_use]
pub fn use_notifier() -> Notifier {
    use_context()
}

/// The latest notice, fading out after four seconds (a CSS animation, restarted for each new notice by its key).
#[component]
pub fn Notices() -> Element {
    let notifier = use_notifier();
    let Some(notice) = notifier.latest() else {
        return rsx! {};
    };
    let kind = match notice.kind {
        NoticeKind::Info => "info",
        NoticeKind::Error => "error",
    };
    // a failure interrupts a screen reader at once (`alert`); a plain note waits (`status`)
    let role = if kind == "error" { "alert" } else { "status" };
    rsx! {
        div { key: "{notice.id}", class: "notice {kind}", role: "{role}", "data-testid": "notice-{kind}", "{notice.text}" }
    }
}
