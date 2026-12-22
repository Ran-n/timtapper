/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:00:22.944338
+ Revised: 	2026/12/22 20:00:22.944338
*/

//! The daily job's plan and its writes, against saved Bandai pages and a fake card API: what is added and taken out,
//! that the list and its portraits are written together, and that a page or a portrait that fails writes nothing.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use timtapper_catalog::CatalogError;
use timtapper_catalog::portrait::filename;
use timtapper_catalog::{LeaderRecord, official};
use timtapper_catalog_fetch::CatalogSource;
use timtapper_leaders::build::Paths;
use timtapper_leaders::official_update::{PageSource, apply, plan};

const OP18_MENU_AND_LEADERS: &str = "op18_leaders.html";

fn fixture(name: &str) -> String {
    std::fs::read_to_string(format!("{}/tests/golden/bandai/{name}", env!("CARGO_MANIFEST_DIR")))
        .expect("the fixture is in the repository")
}

fn real_official_list() -> Vec<LeaderRecord> {
    let data = format!("{}/data/official_leaders.json", env!("CARGO_MANIFEST_DIR"));
    official::parse(&std::fs::read_to_string(data).expect("the official list")).expect("it parses")
}

fn leader(code: &str) -> LeaderRecord {
    LeaderRecord {
        code: code.into(),
        name: "Fake".into(),
        set_code: code.split('-').next().expect("a code").into(),
        set_name: None,
        colors: vec!["Red".into()],
    }
}

fn codes(leaders: &[LeaderRecord]) -> Vec<&str> {
    leaders.iter().map(|leader| leader.code.as_str()).collect()
}

/// The card API as a test needs it: its leaders, and one card whose picture can't be had.
struct Api {
    leaders: Vec<LeaderRecord>,
    no_picture: Option<&'static str>,
}

impl CatalogSource for Api {
    async fn leaders(&self) -> Result<Vec<LeaderRecord>, CatalogError> {
        Ok(self.leaders.clone())
    }

    async fn sources(&self) -> Result<BTreeSet<String>, CatalogError> {
        Ok(BTreeSet::new())
    }

    async fn release_dates(&self) -> Result<BTreeMap<String, String>, CatalogError> {
        Ok(BTreeMap::new())
    }

    async fn official(&self) -> Result<Vec<LeaderRecord>, CatalogError> {
        Ok(Vec::new())
    }

    async fn official_portrait(&self, code: &str) -> Result<Vec<u8>, CatalogError> {
        Err(CatalogError::Invalid(format!("no official portrait in tests: {code}")))
    }

    async fn card_image(&self, code: &str) -> Result<Vec<u8>, CatalogError> {
        if self.no_picture == Some(code) {
            return Err(CatalogError::Invalid(format!("no picture of {code}")));
        }
        Ok(card_png())
    }
}

/// A card-sized picture (the default crop works on it).
fn card_png() -> Vec<u8> {
    let picture = image::RgbImage::from_pixel(400, 560, image::Rgb([200, 120, 90]));
    let mut bytes = Vec::new();
    picture
        .write_to(&mut std::io::Cursor::new(&mut bytes), image::ImageFormat::Png)
        .expect("a PNG");
    bytes
}

/// Bandai's pages as the test needs them: the OP-18 page is the menu and six leaders, the starter deck ST-38 has one,
/// the other sets have no leader; `broken` is a set id whose page can't be read.
struct Pages {
    broken: Option<&'static str>,
}

impl PageSource for Pages {
    async fn page(&self, url: &str) -> Result<String, String> {
        let id = url.rsplit('=').next().unwrap_or_default();
        if url == timtapper_leaders::bandai::LIST_URL {
            return Ok(fixture(OP18_MENU_AND_LEADERS));
        }
        if self.broken == Some(id) {
            return Err(format!("the page {id} can't be read"));
        }
        Ok(match id {
            "569118" => fixture(OP18_MENU_AND_LEADERS),
            "569038" => fixture("st38_leaders.html"),
            _ => fixture("op18_no_leaders.html"),
        })
    }
}

/// A scratch copy of the builder's data folder, and the paths of a run into it.
fn scratch() -> (tempfile::TempDir, Paths) {
    let root = tempfile::tempdir().expect("a folder");
    let data = root.path().join("data");
    std::fs::create_dir_all(&data).expect("the data folder");
    let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
    for name in [
        "official_leaders.json",
        "portrait_crops.json",
        "portrait_overlays.json",
        "watermark.png",
    ] {
        std::fs::copy(source.join(name), data.join(name)).expect("copied");
    }
    let paths = Paths {
        catalogue: root.path().join("leaders.json"),
        portraits: root.path().join("portraits"),
        data,
    };
    (root, paths)
}

#[tokio::test(flavor = "current_thread")]
async fn a_leader_the_card_api_lacks_is_added_and_one_it_lists_now_leaves_the_list() {
    let api = Api {
        leaders: vec![real_official_list()[0].clone()],
        no_picture: None,
    };
    let plan = plan(&Pages { broken: None }, &api, real_official_list(), Duration::ZERO)
        .await
        .expect("planned");
    assert_eq!(
        codes(&plan.added),
        ["OP18-001", "OP18-021", "OP18-022", "OP18-041", "OP18-060", "OP18-079"]
    );
    assert_eq!(plan.removed, ["ST37-001"]);
    assert_eq!(
        codes(&plan.list),
        [
            "OP18-001", "OP18-021", "OP18-022", "OP18-041", "OP18-060", "OP18-079", "ST38-001"
        ]
    );
    assert!(plan.changes());
}

#[tokio::test(flavor = "current_thread")]
async fn a_run_that_finds_nothing_new_changes_nothing() {
    let listed: Vec<LeaderRecord> = [
        "OP18-001", "OP18-021", "OP18-022", "OP18-041", "OP18-060", "OP18-079", "ST38-001",
    ]
    .into_iter()
    .map(leader)
    .collect();
    let api = Api {
        leaders: listed,
        no_picture: None,
    };
    let plan = plan(&Pages { broken: None }, &api, Vec::new(), Duration::ZERO)
        .await
        .expect("planned");
    assert!(plan.added.is_empty() && plan.removed.is_empty());
    assert!(!plan.changes());
}

#[tokio::test(flavor = "current_thread")]
async fn a_page_that_cannot_be_read_is_an_error_and_plans_nothing() {
    let api = Api {
        leaders: Vec::new(),
        no_picture: None,
    };
    let outcome = plan(
        &Pages { broken: Some("569118") },
        &api,
        real_official_list(),
        Duration::ZERO,
    )
    .await;
    assert!(outcome.is_err(), "{outcome:?}");
}

#[tokio::test(flavor = "current_thread")]
async fn apply_writes_the_list_and_the_portraits_of_the_added_leaders() {
    let api = Api {
        leaders: vec![real_official_list()[0].clone()],
        no_picture: None,
    };
    let plan = plan(&Pages { broken: None }, &api, real_official_list(), Duration::ZERO)
        .await
        .expect("planned");
    let (_root, paths) = scratch();
    apply(&plan, &paths, &api).await.expect("written");
    let written =
        official::parse(&std::fs::read_to_string(paths.data.join("official_leaders.json")).expect("the list"))
            .expect("it parses back");
    assert_eq!(codes(&written), codes(&plan.list));
    for leader in &plan.added {
        let portrait = paths.portraits.join(filename(&leader.code).expect("a file name"));
        assert!(portrait.is_file(), "{} has no portrait", leader.code);
    }
}

#[tokio::test(flavor = "current_thread")]
async fn a_portrait_that_fails_writes_no_list() {
    let api = Api {
        leaders: vec![real_official_list()[0].clone()],
        no_picture: None,
    };
    let plan = plan(&Pages { broken: None }, &api, real_official_list(), Duration::ZERO)
        .await
        .expect("planned");
    let broken = Api {
        leaders: api.leaders.clone(),
        no_picture: Some("OP18-041"),
    };
    let (_root, paths) = scratch();
    let before = std::fs::read(paths.data.join("official_leaders.json")).expect("the list");
    assert!(apply(&plan, &paths, &broken).await.is_err());
    let after = std::fs::read(paths.data.join("official_leaders.json")).expect("the list");
    assert_eq!(before, after, "the list named a leader without its portrait");
}
