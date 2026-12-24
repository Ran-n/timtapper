/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 15:24:53.047847
+ Revised: 	2026/12/25 00:04:27.623508
*/

//! Why an import, or an import run, stopped or failed: the sentence the screen shows for it, in the reader's language.
//! Nothing technical reaches the screen: a TCG+ or store message stays in the log.

use timtapper_i18n::Translate;

/// Why an import run stopped (the first four: the event stays queued for a resume), or why one event couldn't be
/// imported (the rest: it is skipped).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportReason {
    /// TCG+'s firewall or rate limit refused a call.
    Blocked,
    /// The TCG+ sign-in has expired and a renewal didn't renew it.
    SignedOut,
    /// TCG+ couldn't be reached.
    Network,
    /// The import couldn't keep its progress (or the event) on this device.
    NotKept,
    /// The player didn't play the event on TCG+.
    NotPlayed,
    /// TCG+ answers this kind of event in a way the app doesn't read yet (a battle royale).
    Unsupported,
    /// TCG+ gave the event no start date.
    NoDate,
    /// The store's rules refused a part of the event (for example, more rounds than an event can hold).
    Refused,
    /// Anything else TCG+ refused or answered in a way the app doesn't read.
    Other,
}

impl ImportReason {
    /// Whether the run stops at the event (it stays queued) rather than skipping it.
    #[must_use]
    pub fn stops_run(self) -> bool {
        matches!(self, Self::Blocked | Self::SignedOut | Self::Network | Self::NotKept)
    }

    /// The sentence for a call that is no import (an entry, a withdrawal, the Upcoming events): nothing is resumed, so
    /// it says to try again. The import's own reasons can't come from such a call and read as "not as expected".
    #[must_use]
    pub fn call_label(self, tr: Translate<'_>) -> String {
        match self {
            Self::Blocked => tr("TCG+ blocked the calls (its firewall or rate limit). Wait a while and try again."),
            Self::SignedOut => tr("Your TCG+ sign-in has expired. Sign in again in Settings."),
            Self::Network => tr("TCG+ couldn't be reached. Check the connection and try again."),
            _ => tr("TCG+ didn't answer as expected. Try again later."),
        }
    }

    /// Whether a call that writes (an entry, a withdrawal) may have gone through all the same: TCG+ was asked, and its
    /// answer didn't come or couldn't be read.
    #[must_use]
    pub fn may_have_gone_through(self) -> bool {
        matches!(self, Self::Network | Self::Other)
    }

    /// The sentence the screen shows for this reason, in the reader's language.
    #[must_use]
    pub fn label(self, tr: Translate<'_>) -> String {
        match self {
            Self::Blocked => {
                tr("TCG+ blocked the calls (its firewall or rate limit). Wait a while, then resume the import.")
            }
            Self::SignedOut => tr("Your TCG+ sign-in has expired. Sign in again, then resume the import."),
            Self::Network => tr("TCG+ couldn't be reached. Check the connection, then resume the import."),
            Self::NotKept => tr("The import couldn't save its progress on this device. Free some space, then resume."),
            Self::NotPlayed => tr("You didn't play this event on TCG+, so it can't be imported."),
            Self::Unsupported => {
                tr("TCG+ answers this kind of event in a way Timtapper doesn't read yet (a battle royale).")
            }
            Self::NoDate => tr("TCG+ gave this event no date, so it can't be imported."),
            Self::Refused => {
                tr("Timtapper's rules refused a part of this event (for example, more rounds than an event can hold).")
            }
            Self::Other => tr("This event couldn't be imported. Try again later."),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ImportReason;

    #[test]
    fn a_call_that_is_no_import_never_speaks_of_one() {
        for reason in [
            ImportReason::Blocked,
            ImportReason::SignedOut,
            ImportReason::Network,
            ImportReason::Other,
        ] {
            let words = reason.call_label(&|s: &str| s.to_owned());
            assert!(!words.contains("import"), "{reason:?}: {words}");
        }
    }
}
