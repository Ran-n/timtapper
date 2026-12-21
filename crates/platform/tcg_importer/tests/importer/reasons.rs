/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 15:25:01.360612
+ Revised: 	2026/12/21 15:25:01.360612
*/

//! Why each failure reads as it does: the stops are the four a run waits at, every other failure is a skip.

use timtapper_events::StoreError;
use timtapper_tcg_import::{ImportReason, MapError};
use timtapper_tcg_importer::ImportError;
use timtapper_tcg_plus::TcgPlusError;

#[test]
fn each_failure_has_the_reason_the_screen_words() {
    let cases = [
        (ImportError::Tcg(TcgPlusError::Blocked), ImportReason::Blocked),
        (ImportError::Tcg(TcgPlusError::SignedOut), ImportReason::SignedOut),
        (
            ImportError::Tcg(TcgPlusError::Network("x".into())),
            ImportReason::Network,
        ),
        (ImportError::Tcg(TcgPlusError::NotPlayed), ImportReason::NotPlayed),
        (
            ImportError::Tcg(TcgPlusError::Unsupported("x".into())),
            ImportReason::Unsupported,
        ),
        (ImportError::Tcg(TcgPlusError::Refused("x".into())), ImportReason::Other),
        (
            ImportError::Tcg(TcgPlusError::Unexpected("x".into())),
            ImportReason::Other,
        ),
        (ImportError::Map(MapError::NoDate), ImportReason::NoDate),
        (
            ImportError::Store(StoreError::Refused(timtapper_events::Refusal::TooManyRounds)),
            ImportReason::Refused,
        ),
        (
            ImportError::Store(StoreError::Database("x".into())),
            ImportReason::NotKept,
        ),
        (ImportError::Keep("x".into()), ImportReason::NotKept),
    ];
    for (error, reason) in cases {
        assert_eq!(error.reason(), reason, "{error}");
    }
}

#[test]
fn only_the_four_waits_stop_a_run() {
    let stops = [
        ImportReason::Blocked,
        ImportReason::SignedOut,
        ImportReason::Network,
        ImportReason::NotKept,
    ];
    for reason in stops {
        assert!(reason.stops_run(), "{reason:?}");
    }
    for reason in [
        ImportReason::NotPlayed,
        ImportReason::Unsupported,
        ImportReason::NoDate,
        ImportReason::Refused,
        ImportReason::Other,
    ] {
        assert!(!reason.stops_run(), "{reason:?}");
    }
}
