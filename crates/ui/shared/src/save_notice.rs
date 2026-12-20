/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/20 10:00:00.000000
+ Revised: 	2026/12/20 02:58:46.586995
*/

//! Telling a failed save once: a [`NoticeOnce`] shared by a tab's clones, and the rule for whether a failure's notice is
//! told now. A stale tab's notice is the stale banner's whenever a banner is on screen, so it is left out then.

use std::rc::Rc;

use timtapper_events::StoreError;
use timtapper_i18n::Translate;

use crate::{Reporter, stale::stale_banner_mounted, store_error_sentence};

/// A notice told once for the whole app, however many places meet the same failure (the clones share it).
#[derive(Clone, Default)]
pub struct NoticeOnce(Rc<std::cell::Cell<bool>>);

impl NoticeOnce {
    /// Whether `error` should be told now: a [`StoreError::Stale`] is told only the first time it is met, anything
    /// else every time.
    #[must_use]
    pub fn should_tell(&self, error: &StoreError) -> bool {
        match error {
            StoreError::Stale => !self.0.replace(true),
            _ => true,
        }
    }
}

/// Whether a failure's notice is told now. A stale tab's is the stale banner's whenever a banner is on screen, so it
/// is left out then; with none on screen it is told once per tab. Every other failure is told.
#[must_use]
pub fn notice_due(notice: &NoticeOnce, error: &StoreError) -> bool {
    match error {
        StoreError::Stale if stale_banner_mounted() => false,
        other => notice.should_tell(other),
    }
}

/// Where the database is kept, which decides what a refused save says: the browser's storage on the web, a file on
/// the device everywhere else.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Storage {
    /// The browser's storage (the web).
    Browser,
    /// A file on the device (Windows, Android).
    Device,
}

impl Storage {
    /// The storage of the target this is built for.
    #[must_use]
    pub const fn here() -> Self {
        if cfg!(target_arch = "wasm32") {
            Self::Browser
        } else {
            Self::Device
        }
    }
}

/// What a refused database keep reads as. A stale tab's sentence is always the store's; any other refusal reads as
/// the browser's sentence on the web, and as the store's on a device, where there is no browser to export from.
#[must_use]
pub fn not_kept_sentence(error: &StoreError, storage: Storage, tr: Translate<'_>) -> String {
    match (error, storage) {
        (StoreError::Stale, _) | (_, Storage::Device) => store_error_sentence(error, tr),
        (_, Storage::Browser) => {
            tr("Could not save to this browser's storage — export a backup before closing the page")
        }
    }
}

/// Tells the person that the database could not be kept: logged with why, and told as a notice in the scope that
/// `reporter` was taken from, unless [`notice_due`] leaves the notice out. It is where a refused database keep is
/// logged as `database not kept` and told; the layers that met it (the keep, the sync, the install) only return it. A
/// save whose caller stopped waiting is logged by the storage instead (`storage::shared`), and a screen logs its own
/// failed change where it meets it.
pub fn tell_not_kept(reporter: Reporter, notice: &NoticeOnce, error: &StoreError) {
    tracing::error!(error = %error, "database not kept");
    if !notice_due(notice, error) {
        return;
    }
    let storage = Storage::here();
    reporter.tell_text(&reporter.with_tr(|tr| not_kept_sentence(error, storage, tr)));
}

#[cfg(test)]
mod tests {
    use timtapper_events::{Refusal, StoreError};

    use timtapper_i18n::Translate;

    use super::{NoticeOnce, Storage, not_kept_sentence};
    use crate::store_error_sentence;

    fn english(text: &str) -> String {
        text.to_owned()
    }

    fn sentence(error: &StoreError, storage: Storage) -> String {
        let tr: Translate<'_> = &english;
        not_kept_sentence(error, storage, tr)
    }

    #[test]
    fn a_device_that_refuses_a_save_is_told_the_store_sentence() {
        let error = StoreError::Database("disk full".into());
        let tr: Translate<'_> = &english;
        assert_eq!(sentence(&error, Storage::Device), store_error_sentence(&error, tr));
        assert!(!sentence(&error, Storage::Device).contains("browser"));
    }

    #[test]
    fn the_browser_refusal_keeps_the_browser_sentence() {
        let error = StoreError::Database("quota exceeded".into());
        assert_eq!(
            sentence(&error, Storage::Browser),
            "Could not save to this browser's storage — export a backup before closing the page"
        );
    }

    #[test]
    fn a_stale_tab_reads_the_store_sentence_on_either_storage() {
        let tr: Translate<'_> = &english;
        let stale = store_error_sentence(&StoreError::Stale, tr);
        assert_eq!(sentence(&StoreError::Stale, Storage::Browser), stale);
        assert_eq!(sentence(&StoreError::Stale, Storage::Device), stale);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_native_build_is_on_a_device() {
        assert_eq!(Storage::here(), Storage::Device);
    }

    #[test]
    fn a_stale_tab_is_told_once_whichever_path_meets_it_first() {
        // the screen's write path and the background path share the one notice of the tab (its clones)
        let screen = NoticeOnce::default();
        let background = screen.clone();
        assert!(
            screen.should_tell(&StoreError::Stale),
            "the first meeting, from the screen, tells"
        );
        assert!(
            !background.should_tell(&StoreError::Stale),
            "the background's later meeting does not"
        );
        assert!(!screen.should_tell(&StoreError::Stale), "nor any later one");
    }

    #[test]
    fn a_stale_tab_told_first_by_the_background_is_not_told_again() {
        let background = NoticeOnce::default();
        let screen = background.clone();
        assert!(background.should_tell(&StoreError::Stale));
        assert!(!screen.should_tell(&StoreError::Stale));
    }

    #[test]
    fn other_failures_are_told_every_time() {
        let notice = NoticeOnce::default();
        let database = StoreError::Database("disk".into());
        assert!(notice.should_tell(&database));
        assert!(notice.should_tell(&database));
        assert!(notice.should_tell(&StoreError::Refused(Refusal::InvalidPlayers)));
        assert!(
            notice.should_tell(&StoreError::Stale),
            "the stale notice is still told once"
        );
        assert!(!notice.should_tell(&StoreError::Stale));
    }
}
