/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:24.103538
+ Revised: 	2026/12/20 17:15:19.673562
*/

//! The catalogue builder: only through a socks5h proxy, the shipped placements read, and a build from a fake source
//! writing the catalogue and the missing portraits. Lifting watermarks is `overlay.rs`.

use std::{
    collections::{BTreeMap, BTreeSet},
    io::Cursor,
    path::Path,
};

use image::{ImageFormat, Rgb, RgbImage};
use timtapper_catalog::portrait::filename;
use timtapper_catalog::{Bundled, CatalogError, LeaderRecord, official};
use timtapper_catalog_fetch::CatalogSource;
use timtapper_leaders::{
    build::{Force, Paths, Report, Sources},
    placements::{parse_faces, parse_overlays},
    proxy::checked,
};

const DATA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/data");

#[test]
fn only_a_socks5h_proxy_with_a_port_is_accepted() {
    assert_eq!(
        checked(Some("socks5h://127.0.0.1:9050")).as_deref(),
        Ok("socks5h://127.0.0.1:9050")
    );
    for bad in [
        None,
        Some(""),
        Some("  "),
        Some("socks5://127.0.0.1:9050"),
        Some("http://proxy:8080"),
        Some("socks5h://host"),
        Some("socks5h://:9050"),
        Some("socks5h://h:port"),
    ] {
        assert!(checked(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn the_shipped_placements_read_and_every_overlay_card_has_faces() {
    let faces =
        parse_faces(&std::fs::read_to_string(format!("{DATA}/portrait_crops.json")).expect("faces")).expect("parse");
    let overlays =
        parse_overlays(&std::fs::read_to_string(format!("{DATA}/portrait_overlays.json")).expect("overlays"))
            .expect("parse");
    assert!(faces.len() >= 100 && !overlays.is_empty());
    assert!(
        overlays.keys().all(|code| faces.contains_key(code)),
        "an overlay card with no placed face"
    );
    assert!(faces.values().all(|f| !f.is_empty()));
    let bundled = Bundled::parse(include_str!("../../../../assets/data/leaders.json")).expect("bundled");
    let unplaced: Vec<&str> = bundled
        .leaders
        .iter()
        .map(|l| l.code.as_str())
        .filter(|c| !faces.contains_key(*c))
        .collect();
    assert!(unplaced.is_empty(), "no face placed for {unplaced:?}");
    for leader in &bundled.leaders {
        assert!(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("../../app/timtapper/assets/leaders/{}.webp", leader.code))
                .is_file(),
            "{} has no portrait",
            leader.code
        );
    }
}

/// The builder's data with no official leaders, so a test's catalogue holds only its own.
fn data_without_official(dir: &Path) -> std::path::PathBuf {
    let data = dir.join("builder-data");
    std::fs::create_dir_all(&data).expect("folder");
    for name in ["portrait_crops.json", "portrait_overlays.json", "watermark.png"] {
        std::fs::copy(format!("{DATA}/{name}"), data.join(name)).expect("copied");
    }
    std::fs::write(data.join("official_leaders.json"), "[]").expect("written");
    data
}

/// A build with `source` as both the card API and the official list.
async fn run(source: &Fake, paths: &Paths, force: Force, today_secs: i64) -> Result<Report, String> {
    let sources = Sources {
        api: source,
        official: source,
    };
    timtapper_leaders::build::run(sources, paths, force, today_secs).await
}

struct Fake {
    leaders: Option<Vec<LeaderRecord>>,
}

fn png() -> Vec<u8> {
    let mut out = Cursor::new(Vec::new());
    RgbImage::from_pixel(600, 838, Rgb([200, 30, 30]))
        .write_to(&mut out, ImageFormat::Png)
        .expect("png");
    out.into_inner()
}

impl CatalogSource for Fake {
    async fn leaders(&self) -> Result<Vec<LeaderRecord>, CatalogError> {
        self.leaders
            .clone()
            .ok_or_else(|| CatalogError::Network("offline".into()))
    }
    async fn sources(&self) -> Result<BTreeSet<String>, CatalogError> {
        Ok(["OP-01".to_owned()].into())
    }
    async fn release_dates(&self) -> Result<BTreeMap<String, String>, CatalogError> {
        Ok([("OP01".to_owned(), "2022-12-02".to_owned())].into())
    }
    async fn official(&self) -> Result<Vec<LeaderRecord>, CatalogError> {
        Ok(Vec::new())
    }
    async fn official_portrait(&self, code: &str) -> Result<Vec<u8>, CatalogError> {
        Err(CatalogError::Network(code.into()))
    }
    /// A card picture; the made-up `OP01-999` answers bytes that aren't one, and so does `OP01-998` from a source
    /// that lists leaders (the card API), not from one that lists none (the official pictures).
    async fn card_image(&self, code: &str) -> Result<Vec<u8>, CatalogError> {
        Ok(
            if code == "OP01-999" || (code == "OP01-998" && self.leaders.is_some()) {
                b"not an image".to_vec()
            } else {
                png()
            },
        )
    }
}

fn record(code: &str) -> LeaderRecord {
    LeaderRecord {
        code: code.into(),
        name: "Zoro".into(),
        set_code: "OP01".into(),
        set_name: None,
        colors: vec!["Red".into()],
    }
}

#[tokio::test]
async fn a_build_writes_the_catalogue_and_only_missing_portraits_unless_forced() {
    let dir = tempfile::tempdir().expect("dir");
    let paths = Paths {
        catalogue: dir.path().join("data/leaders.json"),
        portraits: dir.path().join("leaders"),
        data: data_without_official(dir.path()),
    };
    std::fs::create_dir_all(&paths.portraits).expect("folder");
    std::fs::write(paths.portraits.join("OP01-001.webp"), b"kept").expect("existing");
    let source = Fake {
        leaders: Some(vec![record("OP01-001"), record("OP01-060")]),
    };
    let report = run(&source, &paths, Force::No, 1_798_761_600).await.expect("builds");
    assert_eq!((report.leaders, report.written, report.failed.len()), (2, 1, 0));
    assert_eq!(
        std::fs::read(paths.portraits.join("OP01-001.webp")).expect("kept"),
        b"kept"
    );
    let made =
        image::load_from_memory(&std::fs::read(paths.portraits.join("OP01-060.webp")).expect("made")).expect("webp");
    assert_eq!((made.width(), made.height()), (160, 160));
    let written = Bundled::parse(&std::fs::read_to_string(&paths.catalogue).expect("json")).expect("parses");
    assert_eq!(
        (written.generated.as_deref(), written.leaders.len()),
        (Some("2027-01-01T00:00:00Z"), 2)
    );
    let forced = run(&source, &paths, Force::Yes, 1_798_761_600).await.expect("builds");
    assert_eq!(forced.written, 2);
}

#[tokio::test]
async fn a_build_without_leaders_writes_nothing() {
    let dir = tempfile::tempdir().expect("dir");
    let paths = Paths {
        catalogue: dir.path().join("leaders.json"),
        portraits: dir.path().join("leaders"),
        data: data_without_official(dir.path()),
    };
    let err = run(&Fake { leaders: None }, &paths, Force::No, 0)
        .await
        .expect_err("fails");
    assert!(err.contains("offline"), "{err}");
    assert!(!paths.catalogue.exists() && !paths.portraits.exists());
}

#[tokio::test]
async fn a_card_that_isnt_a_picture_is_reported_and_the_others_still_made() {
    let dir = tempfile::tempdir().expect("dir");
    let paths = Paths {
        catalogue: dir.path().join("leaders.json"),
        portraits: dir.path().join("leaders"),
        data: data_without_official(dir.path()),
    };
    let source = Fake {
        leaders: Some(vec![record("OP01-999"), record("OP01-060")]),
    };
    let report = run(&source, &paths, Force::No, 0).await.expect("builds");
    assert_eq!(
        (report.written, report.failed.clone()),
        (1, vec!["OP01-999".to_owned()])
    );
    assert!(!paths.portraits.join("OP01-999.webp").exists());
}

#[test]
fn the_workspace_paths_are_the_bundled_catalogue_portraits_and_data() {
    let paths = Paths::workspace();
    assert!(paths.catalogue.is_file(), "{}", paths.catalogue.display());
    assert!(paths.portraits.is_dir(), "{}", paths.portraits.display());
    assert_eq!(paths.data, std::path::Path::new(DATA));
}

#[tokio::test]
async fn a_failed_portrait_leaves_the_catalogue_unwritten_so_no_code_lacks_its_file() {
    let dir = tempfile::tempdir().expect("dir");
    let paths = Paths {
        catalogue: dir.path().join("leaders.json"),
        portraits: dir.path().join("leaders"),
        data: data_without_official(dir.path()),
    };
    let source = Fake {
        leaders: Some(vec![record("OP01-999"), record("OP01-060")]),
    };
    let report = run(&source, &paths, Force::No, 0).await.expect("builds");
    assert_eq!(report.failed, vec!["OP01-999".to_owned()]);
    assert!(
        !paths.catalogue.exists(),
        "the list names OP01-999, which has no portrait"
    );
}

#[test]
fn every_bundled_leader_has_its_portrait_file() {
    let paths = Paths::workspace();
    let bundled = Bundled::parse(&std::fs::read_to_string(&paths.catalogue).expect("json")).expect("parses");
    let missing: Vec<String> = bundled
        .leaders
        .iter()
        .filter_map(|leader| {
            let file = paths.portraits.join(filename(&leader.code).expect("a card code"));
            (!file.is_file()).then(|| leader.code.clone())
        })
        .collect();
    assert_eq!(missing, Vec::<String>::new(), "bundled leaders without a portrait file");
}

/// A leader as `official_leaders.json` gives it.
fn official_record(code: &str, name: &str) -> LeaderRecord {
    LeaderRecord {
        name: name.into(),
        set_code: code[..4].into(),
        ..record(code)
    }
}

#[tokio::test]
async fn a_released_leader_the_card_api_lacks_is_added_with_its_official_picture() {
    let dir = tempfile::tempdir().expect("dir");
    let paths = Paths {
        catalogue: dir.path().join("leaders.json"),
        portraits: dir.path().join("leaders"),
        data: data_without_official(dir.path()),
    };
    let extra = [
        official_record("OP01-998", "Luffy"),
        official_record("OP01-060", "Not this"),
    ];
    let json = serde_json::to_string(&extra).expect("json");
    std::fs::write(paths.data.join("official_leaders.json"), json).expect("written");
    let api = Fake {
        leaders: Some(vec![record("ST01-001"), record("OP01-060")]),
    };
    let sources = Sources {
        api: &api,
        official: &Fake { leaders: None },
    };
    let report = timtapper_leaders::build::run(sources, &paths, Force::No, 0)
        .await
        .expect("builds");
    assert_eq!((report.leaders, report.written, report.failed.len()), (3, 3, 0));
    assert!(paths.portraits.join("OP01-998.webp").is_file());

    let (leaders, added) = official::merge(api.leaders.clone().expect("leaders"), extra.to_vec());
    let names: Vec<_> = leaders.iter().map(|l| (l.code.as_str(), l.name.as_str())).collect();
    assert_eq!(
        names,
        [("OP01-060", "Zoro"), ("OP01-998", "Luffy"), ("ST01-001", "Zoro")]
    );
    assert_eq!(added, ["OP01-998".to_owned()].into());
}

#[test]
fn an_official_leader_must_be_complete_and_of_its_set() {
    let shipped = std::fs::read_to_string(format!("{DATA}/official_leaders.json")).expect("file");
    assert!(official::parse(&shipped).is_ok());
    let right = official_record("ST37-001", "Luffy");
    let no_name = LeaderRecord {
        name: " ".into(),
        ..right.clone()
    };
    let no_colour = LeaderRecord {
        colors: vec![],
        ..right.clone()
    };
    let other_set = LeaderRecord {
        set_code: "ST38".into(),
        ..right.clone()
    };
    for wrong in [no_name, no_colour, other_set] {
        let json = serde_json::to_string(&[&right, &wrong]).expect("json");
        assert!(official::parse(&json).is_err(), "{wrong:?}");
    }
    assert!(official::parse("{").is_err());
}
