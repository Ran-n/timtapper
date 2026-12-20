/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/20 10:00:00.000000
+ Revised: 	2026/12/20 02:24:05.177745
*/

//! Telling a failed save once: a [`NoticeOnce`] shared by a tab's clones, and the rule for whether a failure's notice is
//! told now. A stale tab's notice is the stale banner's whenever a banner is on screen, so it is left out then.

use std::rc::Rc;

use timtapper_events::StoreError;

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

/// Tells the person that the database could not be kept: logged with why, and told as a notice in the scope that
/// `reporter` was taken from, unless [`notice_due`] leaves the notice out. This is the one place a refused save is
/// logged, so the layers that met it (the keep, the sync, the install) only return it.
pub fn tell_not_kept(reporter: Reporter, notice: &NoticeOnce, error: &StoreError) {
    tracing::error!(error = %error, "database not kept");
    if !notice_due(notice, error) {
        return;
    }
    match error {
        StoreError::Stale => reporter.tell_text(&reporter.with_tr(|tr| store_error_sentence(error, tr))),
        _ => reporter.tell("Could not save to this browser's storage — export a backup before closing the page"),
    }
}

#[cfg(test)]
mod tests {
    use timtapper_events::{Refusal, StoreError};

    use super::NoticeOnce;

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
