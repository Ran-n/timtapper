/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:22.002862
+ Revised: 	2026/12/20 17:15:19.085260
*/

//! A full update: leaders stored, only missing portraits downloaded (four at most at once), failures counted and
//! survived, nothing stored when the leaders can't be fetched.

use timtapper_catalog::{Bundled, LeaderStore};
use timtapper_catalog_fetch::{DirPortraits, PORTRAIT_DOWNLOADS, PortraitFolder, SyncError, Updater};

use crate::fakes::{FakeSource, FakeStore, record};

pub fn bundled(codes: &[&str]) -> Bundled {
    Bundled {
        generated: None,
        sources: vec!["OP-01".into()],
        releases: std::collections::BTreeMap::new(),
        leaders: codes.iter().map(|c| record(c)).collect(),
    }
}

const NEW: [&str; 10] = [
    "OP20-001", "OP20-002", "OP20-003", "OP20-004", "OP20-005", "OP20-006", "OP20-007", "OP20-008", "OP20-009",
    "OP20-010",
];

#[tokio::test]
async fn an_update_stores_leaders_and_downloads_only_missing_portraits() {
    let dir = tempfile::tempdir().expect("dir");
    let portraits = DirPortraits::open(dir.path()).expect("folder");
    portraits.save("OP20-002", b"old").expect("saved before");
    let mut codes = vec!["OP01-001"];
    codes.extend(&NEW[..3]);
    let source = FakeSource::new(&codes);
    let shipped = bundled(&["OP01-001"]);
    let updater = Updater {
        source: &source,
        portraits: &portraits,
        bundled: &shipped,
    };
    let mut store = FakeStore::default();
    let result = updater.sync(&mut store).await.expect("syncs");
    assert_eq!((result.added, result.updated, result.failed_portraits), (4, 0, 0));
    assert_eq!(
        *source.images_asked.borrow(),
        ["OP20-001", "OP20-003"],
        "not bundled, not downloaded before"
    );
    assert!(portraits.has("OP20-003") && portraits.read("OP20-002").as_deref() == Some(&b"old"[..]));
    assert_eq!(result.sources, Some(["OP-01".to_owned()].into()));
    assert_eq!(store.release_dates().expect("days").len(), 1);
}

#[tokio::test]
async fn portraits_download_four_at_most_at_once_and_one_failure_spares_the_rest() {
    let dir = tempfile::tempdir().expect("dir");
    let portraits = DirPortraits::open(dir.path()).expect("folder");
    let mut source = FakeSource::new(&NEW);
    source.broken_images = vec!["OP20-005".into()];
    let shipped = bundled(&[]);
    let updater = Updater {
        source: &source,
        portraits: &portraits,
        bundled: &shipped,
    };
    let result = updater.sync(&mut FakeStore::default()).await.expect("syncs");
    assert_eq!(result.failed_portraits, 1);
    assert_eq!(NEW.iter().filter(|c| portraits.has(c)).count(), 9);
    assert!(
        source.most_in_flight.get() > 1 && source.most_in_flight.get() <= PORTRAIT_DOWNLOADS,
        "{}",
        source.most_in_flight.get()
    );
}

#[tokio::test]
async fn a_missing_set_list_or_release_days_dont_fail_the_update() {
    let dir = tempfile::tempdir().expect("dir");
    let portraits = DirPortraits::open(dir.path()).expect("folder");
    let mut source = FakeSource::new(&["OP01-001"]);
    source.sources = None;
    source.releases = None;
    let shipped = bundled(&["OP01-001"]);
    let updater = Updater {
        source: &source,
        portraits: &portraits,
        bundled: &shipped,
    };
    let mut store = FakeStore::default();
    let result = updater.sync(&mut store).await.expect("syncs");
    assert_eq!((result.added, result.sources), (1, None));
    assert!(store.releases.is_empty());
}

#[tokio::test]
async fn leaders_that_cant_be_fetched_or_stored_fail_the_update_and_store_nothing() {
    let dir = tempfile::tempdir().expect("dir");
    let portraits = DirPortraits::open(dir.path()).expect("folder");
    let mut source = FakeSource::new(&["OP20-001"]);
    source.leaders = None;
    let shipped = bundled(&[]);
    let updater = Updater {
        source: &source,
        portraits: &portraits,
        bundled: &shipped,
    };
    let mut store = FakeStore::default();
    assert!(matches!(updater.sync(&mut store).await, Err(SyncError::Catalog(_))));
    assert!(store.leaders.is_empty() && source.images_asked.borrow().is_empty());
    let source = FakeSource::new(&["OP20-001"]);
    let updater = Updater {
        source: &source,
        portraits: &portraits,
        bundled: &shipped,
    };
    let mut refusing = FakeStore {
        refuse: true,
        ..FakeStore::default()
    };
    let err = updater.sync(&mut refusing).await.expect_err("refused");
    assert_eq!(err.to_string(), "disk full");
    assert!(
        source.images_asked.borrow().is_empty(),
        "no portrait for a leader not stored"
    );
}

#[tokio::test]
async fn a_leader_only_timtappers_own_list_has_is_added_with_its_own_portrait() {
    let dir = tempfile::tempdir().expect("dir");
    let portraits = DirPortraits::open(dir.path()).expect("folder");
    let mut source = FakeSource::new(&["ST36-001"]);
    let mut listed = record("ST36-001");
    listed.name = "The own list's".into();
    source.official = Some(vec![record("ST37-001"), listed]);
    let shipped = bundled(&[]);
    let updater = Updater {
        source: &source,
        portraits: &portraits,
        bundled: &shipped,
    };
    let mut store = FakeStore::default();
    let result = updater.sync(&mut store).await.expect("syncs");
    assert_eq!((result.added, result.failed_portraits), (2, 0));
    assert_eq!(store.leaders["ST36-001"].name, "Leader ST36-001", "the card list wins");
    assert_eq!(*source.images_asked.borrow(), ["ST36-001"]);
    assert_eq!(*source.official_asked.borrow(), ["ST37-001"]);
    assert!(portraits.has("ST37-001"));
}

#[tokio::test]
async fn an_unreadable_own_list_doesnt_fail_the_update() {
    let dir = tempfile::tempdir().expect("dir");
    let portraits = DirPortraits::open(dir.path()).expect("folder");
    let mut source = FakeSource::new(&["ST36-001"]);
    source.official = None;
    let shipped = bundled(&[]);
    let updater = Updater {
        source: &source,
        portraits: &portraits,
        bundled: &shipped,
    };
    let result = updater.sync(&mut FakeStore::default()).await.expect("syncs");
    assert_eq!(result.added, 1);
}
