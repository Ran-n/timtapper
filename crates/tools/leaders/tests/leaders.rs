/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:24.103538
+ Revised: 	2026/12/07 00:28:11.056262
*/

//! The catalogue builder: only through a socks5h proxy, the shipped placements read, watermarks lifted, and a build
//! from a fake source writing the catalogue and the missing portraits.

use std::{
    collections::{BTreeMap, BTreeSet},
    io::Cursor,
    path::Path,
};

use image::{GrayImage, ImageFormat, Luma, Rgb, RgbImage};
use timtapper_catalog::{Bundled, CatalogError, LeaderRecord};
use timtapper_catalog_fetch::CatalogSource;
use timtapper_leaders::{
    build::{Force, Paths, run},
    overlay::{Overlay, WATERMARK_ALPHA, Word, lift},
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

fn blended(colour: [u8; 3]) -> Rgb<u8> {
    let blend = |c: u8| {
        let v = (255.0 * WATERMARK_ALPHA + f64::from(c) * (1.0 - WATERMARK_ALPHA)).round();
        (0..=255u8).find(|b| f64::from(*b) >= v).unwrap_or(255)
    };
    Rgb(colour.map(blend))
}

#[test]
fn a_lifted_watermark_gives_back_the_art_and_leaves_the_rest() {
    let art = [12u8, 200, 90];
    let mut card = RgbImage::from_pixel(200, 280, Rgb(art));
    for (x, y, p) in card.enumerate_pixels_mut() {
        if (40..160).contains(&x) && (100..140).contains(&y) {
            *p = blended(art);
        }
    }
    let overlay = Overlay {
        boxes: vec![[0.2, 0.5, 0.8, 0.7]],
        word: None,
        alpha: WATERMARK_ALPHA,
    };
    let lifted = lift(&card, &overlay, None).expect("lifts");
    let centre = lifted.get_pixel(100, 120).0;
    assert!(centre.iter().zip(art).all(|(a, b)| a.abs_diff(b) <= 2), "{centre:?}");
    assert_eq!(lifted.get_pixel(5, 5).0, art, "far from the box: untouched");
}

#[test]
fn a_solid_word_is_painted_from_the_art_around_it() {
    let mut card = RgbImage::from_pixel(200, 280, Rgb([30, 60, 90]));
    let glyphs = GrayImage::from_fn(50, 10, |x, _| Luma([if x % 10 < 6 { 255 } else { 0 }]));
    for (x, y, p) in card.enumerate_pixels_mut() {
        if (20..120).contains(&x) && (100..120).contains(&y) && (x - 20) % 20 < 12 {
            *p = Rgb([255, 255, 255]);
        }
    }
    let overlay = Overlay {
        boxes: Vec::new(),
        word: Some(Word {
            x: 0.1,
            y: 0.5,
            width: 0.5,
        }),
        alpha: 1.0,
    };
    let filled = lift(&card, &overlay, Some(&glyphs)).expect("fills");
    let p = filled.get_pixel(25, 105).0;
    assert!(p.iter().zip([30u8, 60, 90]).all(|(a, b)| a.abs_diff(b) <= 8), "{p:?}");
}

#[test]
fn impossible_overlays_are_refused() {
    let card = RgbImage::new(10, 10);
    let word = Overlay {
        boxes: Vec::new(),
        word: Some(Word {
            x: 0.0,
            y: 0.0,
            width: 0.5,
        }),
        alpha: WATERMARK_ALPHA,
    };
    assert!(lift(&card, &word, None).is_err(), "a word needs its glyphs");
    for alpha in [0.0, -0.1, 1.01] {
        assert!(
            lift(
                &card,
                &Overlay {
                    boxes: Vec::new(),
                    word: None,
                    alpha
                },
                None
            )
            .is_err(),
            "{alpha}"
        );
    }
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
    /// A card picture; the made-up `OP01-999` answers bytes that aren't one.
    async fn card_image(&self, code: &str) -> Result<Vec<u8>, CatalogError> {
        Ok(if code == "OP01-999" {
            b"not an image".to_vec()
        } else {
            png()
        })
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
        data: DATA.into(),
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
        (Some("2027-01-01"), 2)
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
        data: DATA.into(),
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
        data: DATA.into(),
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
