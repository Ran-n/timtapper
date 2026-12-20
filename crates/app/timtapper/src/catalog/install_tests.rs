/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/20 02:33:40.596483
+ Revised: 	2026/12/20 03:06:45.708247
*/

//! The start's install cut off or refused at each step, then started again. Whatever happened in the first start, the
//! second must open with the bundled list in the store, and the resync flag must say what the check still owes.
//! A cut-off start is simulated by its persisted state: a failed keep (the browser's copy never saved, so the next
//! start loads the database as it was) replays the database from before, while a refused mark or stamp keeps it.

use timtapper_catalog::LeaderStore;
use timtapper_events::StoreError;
use timtapper_prefs::{BUNDLED_LEADERS, LEADERS_CHECKED, LEADERS_RESYNC};
use timtapper_storage::{SharedStore, Write};
use timtapper_ui_shared::SettingsStore;

use super::bundled;
use super::fixtures::{Memory, Refusing, corrected_store, empty_store, python_store, run};
use super::install_if_due;

/// The database and settings a start begins with.
#[derive(Clone, Copy, Debug)]
enum Before {
    /// A first start.
    Empty,
    /// The Python app's 1.5.0: five leaders, no stamp.
    Python15,
    /// 2.3.1: the bundled list with a leader corrected online, no stamp.
    Corrected231,
    /// Killed after the mark, before the install: Python's database with the resync and check marks written.
    KilledAfterMark,
}

/// The fault a start meets.
#[derive(Clone, Copy, Debug)]
enum Fault {
    /// None.
    Nothing,
    /// The resync flag can't be written.
    MarkResync,
    /// The leader write fails.
    Install,
    /// The keep is refused because another tab saved first.
    KeepStale,
    /// The keep fails in the browser.
    KeepDatabase,
    /// The stamp can't be written.
    Stamp,
}

/// What a start does: opens with nothing to tell, opens and tells the person, or stops.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Outcome {
    Opens,
    Unsaved,
    Stops,
}

/// Which leaders the store holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Held {
    Nothing,
    Python,
    Bundled,
}

struct Case {
    name: &'static str,
    before: Before,
    fault: Fault,
    /// What the faulted start does.
    first: Outcome,
    /// The leaders right after the faulted start.
    held_after_first: Held,
    /// Whether the faulted start's database was kept, so the next start loads it (else it loads `before` again).
    kept: bool,
    /// Whether the resync flag is pending once both starts ran.
    resync_after_both: bool,
}

const CASES: [Case; 10] = [
    Case {
        name: "a first start installs the list and marks the resync",
        before: Before::Empty,
        fault: Fault::Nothing,
        first: Outcome::Opens,
        held_after_first: Held::Bundled,
        kept: true,
        resync_after_both: true,
    },
    Case {
        name: "a refused mark on an empty catalogue installs anyway, with no resync",
        before: Before::Empty,
        fault: Fault::MarkResync,
        first: Outcome::Opens,
        held_after_first: Held::Bundled,
        kept: true,
        resync_after_both: false,
    },
    Case {
        name: "a refused mark with leaders installs nothing this start and tells the person",
        before: Before::Python15,
        fault: Fault::MarkResync,
        first: Outcome::Unsaved,
        held_after_first: Held::Python,
        kept: true,
        resync_after_both: true,
    },
    Case {
        name: "a 2.3.1 database keeps its online correction through a refused mark, and tells the person",
        before: Before::Corrected231,
        fault: Fault::MarkResync,
        first: Outcome::Unsaved,
        held_after_first: Held::Bundled,
        kept: true,
        resync_after_both: true,
    },
    Case {
        name: "a failed install with leaders opens on them and tells the person",
        before: Before::Python15,
        fault: Fault::Install,
        first: Outcome::Unsaved,
        held_after_first: Held::Python,
        kept: false,
        resync_after_both: true,
    },
    Case {
        name: "a failed install of an empty catalogue stops the start",
        before: Before::Empty,
        fault: Fault::Install,
        first: Outcome::Stops,
        held_after_first: Held::Nothing,
        kept: false,
        resync_after_both: true,
    },
    Case {
        name: "a keep refused because another tab saved stops the start",
        before: Before::Python15,
        fault: Fault::KeepStale,
        first: Outcome::Stops,
        held_after_first: Held::Bundled,
        kept: false,
        resync_after_both: true,
    },
    Case {
        name: "a keep the browser refuses opens and tells the person",
        before: Before::Python15,
        fault: Fault::KeepDatabase,
        first: Outcome::Unsaved,
        held_after_first: Held::Bundled,
        kept: false,
        resync_after_both: true,
    },
    Case {
        name: "a stamp that can't be remembered is installed again at the next start",
        before: Before::Python15,
        fault: Fault::Stamp,
        first: Outcome::Opens,
        held_after_first: Held::Bundled,
        kept: true,
        resync_after_both: true,
    },
    Case {
        name: "killed after the mark: the next start installs and the resync is still pending",
        before: Before::KilledAfterMark,
        fault: Fault::Nothing,
        first: Outcome::Opens,
        held_after_first: Held::Bundled,
        kept: true,
        resync_after_both: true,
    },
];

/// The database and settings before the start, and the leaders it holds.
fn setup(before: Before) -> (SharedStore, Memory) {
    match before {
        Before::Empty => (empty_store(), Memory::default()),
        Before::Python15 => (python_store(), Memory::default()),
        Before::Corrected231 => (corrected_store().0, Memory::default()),
        Before::KilledAfterMark => {
            let memory = Memory::default();
            memory.set(LEADERS_RESYNC, "1").expect("set");
            memory.set(LEADERS_CHECKED, "0").expect("set");
            (python_store(), memory)
        }
    }
}

/// Arms the fault in `store` and returns the settings that refuse it.
fn arm(fault: Fault, store: &SharedStore, memory: Memory) -> Refusing {
    match fault {
        Fault::Install => store.fail_next(Write::Leaders, StoreError::Database("disk full".into())),
        Fault::KeepStale => store.fail_next(Write::Keep, StoreError::Stale),
        Fault::KeepDatabase => store.fail_next(Write::Keep, StoreError::Database("the browser refused".into())),
        Fault::Nothing | Fault::MarkResync | Fault::Stamp => {}
    }
    let key = match fault {
        Fault::MarkResync => Some(LEADERS_RESYNC),
        Fault::Stamp => Some(BUNDLED_LEADERS),
        _ => None,
    };
    Refusing { inner: memory, key }
}

fn outcome<T>(result: &Result<Option<T>, StoreError>) -> Outcome {
    match result {
        Ok(None) => Outcome::Opens,
        Ok(Some(_)) => Outcome::Unsaved,
        Err(_) => Outcome::Stops,
    }
}

fn held(store: &SharedStore) -> Held {
    let count = store.leaders().expect("reads").len();
    if count == 0 {
        Held::Nothing
    } else if count == bundled().expect("parses").leaders.len() {
        Held::Bundled
    } else {
        Held::Python
    }
}

fn resync_pending(memory: &Memory) -> bool {
    memory.get(LEADERS_RESYNC).as_deref() == Some("1")
}

#[test]
fn every_cut_and_refusal_leaves_the_next_start_with_the_leaders_and_a_pending_resync() {
    for case in CASES {
        let (mut store, memory) = setup(case.before);
        let settings = arm(case.fault, &store, memory);
        let first = run(install_if_due(&mut store, &settings));
        assert_eq!(outcome(&first), case.first, "{}: the first start", case.name);
        assert_eq!(
            held(&store),
            case.held_after_first,
            "{}: leaders after the first start",
            case.name
        );
        // the next start loads the database as the browser or the disk kept it
        let mut kept = if case.kept { store } else { setup(case.before).0 };
        let second = run(install_if_due(&mut kept, &settings.inner));
        assert_eq!(outcome(&second), Outcome::Opens, "{}: the next start opens", case.name);
        assert_eq!(
            held(&kept),
            Held::Bundled,
            "{}: the next start has the bundled list",
            case.name
        );
        assert_eq!(
            resync_pending(&settings.inner),
            case.resync_after_both,
            "{}: the resync flag",
            case.name
        );
        assert_eq!(
            settings.inner.get(BUNDLED_LEADERS),
            bundled().expect("parses").generated,
            "{}: the stamp is remembered once the list is kept",
            case.name
        );
    }
}

#[test]
fn a_stamp_refused_after_the_keep_is_remembered_by_the_next_start() {
    let (mut store, memory) = setup(Before::Python15);
    let settings = arm(Fault::Stamp, &store, memory);
    run(install_if_due(&mut store, &settings)).expect("opens");
    assert_eq!(settings.inner.get(BUNDLED_LEADERS), None, "the stamp was refused");
    assert_eq!(held(&store), Held::Bundled, "the kept list is in place");
    run(install_if_due(&mut store, &settings.inner)).expect("opens");
    assert_eq!(
        settings.inner.get(BUNDLED_LEADERS),
        bundled().expect("parses").generated,
        "the next start installs again and remembers it"
    );
}
