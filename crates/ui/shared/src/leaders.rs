/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:53:21.009970
+ Revised: 	2026/12/23 02:16:40.101507
*/

//! The leader catalogue as screens use it: every leader by card code, read from the shared database once per change
//! (a memo on the store's revision, provided by the shell, so a screen of many tiles reads it once), and an event's
//! leader with its catalogue colours.

use std::{collections::BTreeMap, rc::Rc};

use dioxus::prelude::*;

use timtapper_catalog::{Leader, LeaderStore, STAND_IN_NAME};
use timtapper_events::LeaderRef;

use crate::{Appearance, FailureOnce, use_appearance, use_services};

/// The catalogue every screen shares: read again only when the store changes (a write bumps its revision) or the
/// language does (the stand-in's name is translated).
#[derive(Clone, Copy)]
struct Catalogue {
    leaders: Memo<Rc<BTreeMap<String, Leader>>>,
    releases: Memo<Rc<BTreeMap<String, String>>>,
}

/// Provides the shared catalogue and the set release dates: call once, below the services, in the shell (and the test
/// harness). Both are read on every change of the store, so a failure that stays is logged once ([`FailureOnce`]).
pub fn provide_leaders() {
    let services = use_services();
    let release_services = services.clone();
    let appearance = use_appearance();
    let failures: Rc<FailureOnce> = use_hook(Rc::default);
    let leaders = use_memo(move || {
        let read = services.read(LeaderStore::leaders);
        if let Some(error) = failures.record(&read) {
            tracing::error!(error = %error, "leaders unreadable");
        }
        let leaders = read.unwrap_or_default();
        Rc::new(
            leaders
                .into_iter()
                .map(|l| (l.code.clone(), in_words(l, &appearance)))
                .collect::<BTreeMap<_, _>>(),
        )
    });
    let release_failures: Rc<FailureOnce> = use_hook(Rc::default);
    let releases = use_memo(move || {
        let read = release_services.read(LeaderStore::release_dates);
        if let Some(error) = release_failures.record(&read) {
            tracing::error!(error = %error, "release dates unreadable");
        }
        Rc::new(read.unwrap_or_default())
    });
    use_context_provider(|| Catalogue { leaders, releases });
}

/// The release day of every set (`YYYY-MM-DD` by code), read with the catalogue; empty (and logged) when the database
/// can't be read. Subscribes the caller to the next change.
///
/// # Panics
/// Outside the shell, which provides the catalogue ([`provide_leaders`]).
#[must_use]
pub fn use_release_dates() -> Rc<BTreeMap<String, String>> {
    let Catalogue { releases, .. } = use_context();
    releases()
}

/// `leader` as the person reads it: the stand-in's name is translated.
pub(crate) fn in_words(leader: Leader, appearance: &Appearance) -> Leader {
    if leader.is_stand_in() {
        let name = appearance.tr(STAND_IN_NAME);
        return Leader { name, ..leader };
    }
    leader
}

/// Every leader in the catalogue by card code; empty (and logged) when the database can't be read. Subscribes the
/// caller to the next change.
///
/// # Panics
/// Outside the shell, which provides the catalogue ([`provide_leaders`]).
#[must_use]
pub fn use_leaders() -> Rc<BTreeMap<String, Leader>> {
    let Catalogue { leaders, .. } = use_context();
    leaders()
}

/// `reference` as the catalogue knows it (name and colours); a leader the catalogue lacks keeps the event's name and
/// has no colours.
#[must_use]
pub fn leader_of(reference: &LeaderRef, leaders: &BTreeMap<String, Leader>) -> Leader {
    leaders.get(&reference.code).cloned().unwrap_or_else(|| Leader {
        id: 0,
        code: reference.code.clone(),
        name: reference.name.clone(),
        set_code: None,
        colors: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use dioxus::prelude::*;

    use super::use_leaders;
    use crate::{
        Services,
        test_support::{Harness, Setup, Unreadable, logged, redraw_after_write},
        use_services,
    };

    thread_local! {
        /// The reader's services, taken while it rendered so a test can write (a redraw).
        static READER: RefCell<Option<Services>> = const { RefCell::new(None) };
    }

    /// A screen of the catalogue: it reads the leaders through the shared memo.
    #[component]
    fn Reader() -> Element {
        let services = use_services();
        use_hook(move || READER.with_borrow_mut(|s| *s = Some(services.clone())));
        // the handle goes when the screen does, so the database file closes before its folder is removed
        use_drop(|| READER.with_borrow_mut(|s| *s = None));
        let leaders = use_leaders();
        rsx! { "{leaders.len()}" }
    }

    fn reader_app(setup: Setup) -> Element {
        rsx! { Harness { setup, Reader {} } }
    }

    #[test]
    fn a_catalogue_that_cannot_be_read_is_logged_once_however_often_the_store_changes() {
        let fixture = Unreadable::new();
        fixture.break_leaders();
        let mut dom = VirtualDom::new_with_props(reader_app, fixture.setup.clone());
        let log = logged(|| {
            dom.rebuild_in_place();
            let services = READER.with_borrow(Clone::clone).expect("the reader's services");
            let _ = redraw_after_write(&mut dom, &services);
            let _ = redraw_after_write(&mut dom, &services);
        });
        assert_eq!(log.matches("leaders unreadable").count(), 1, "{log}");
    }
}
