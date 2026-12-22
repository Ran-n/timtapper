/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:23.206413
+ Revised: 	2026/12/22 20:00:23.111744
*/

//! The build itself: fetch the leaders, set ids and release days, then the bundled portraits that are missing (or all,
//! with `--force`), cropped at their placed faces with the watermark lifted, as lossy WebP like the ones already
//! bundled; last `assets/data/leaders.json`, once every portrait it lists is there.

use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

use image::GrayImage;
use timtapper_catalog::{
    Bundled, CatalogError, official,
    portrait::{DEFAULT_FACE, Face, SIZE, crop_image, filename},
    stamp_from_unix,
};
use timtapper_catalog_fetch::CatalogSource;

use crate::{overlay, placements};

/// The bundled WebP quality, as the Python builder wrote them.
const WEBP_QUALITY: f32 = 82.0;

/// Where the build reads and writes.
pub struct Paths {
    /// `assets/data/leaders.json`.
    pub catalogue: PathBuf,
    /// `crates/app/timtapper/assets/leaders/`: inside the app crate, where `asset!` can bundle them.
    pub portraits: PathBuf,
    /// The builder's `data/` folder: placements and the glyph mask.
    pub data: PathBuf,
}

impl Paths {
    /// The workspace's own folders.
    #[must_use]
    pub fn workspace() -> Self {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        Self {
            catalogue: root.join("assets/data/leaders.json"),
            portraits: root.join("crates/app/timtapper/assets/leaders"),
            data: Path::new(env!("CARGO_MANIFEST_DIR")).join("data"),
        }
    }
}

/// Where a build fetches from.
pub struct Sources<'a, S> {
    /// The card API: leaders, set ids, release days and pictures.
    pub api: &'a S,
    /// The official card list, for the pictures of [`official`]'s leaders.
    pub official: &'a S,
}

impl<'a, S> Sources<'a, S> {
    /// Where leader `code`'s picture is: the official list for one of the `unlisted`, else the card API.
    fn pictures(&self, code: &str, unlisted: &BTreeSet<String>) -> &'a S {
        if unlisted.contains(code) {
            self.official
        } else {
            self.api
        }
    }
}

/// What a build did.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// Leaders written to the catalogue.
    pub leaders: usize,
    /// Portraits written.
    pub written: usize,
    /// Cards whose portrait failed.
    pub failed: Vec<String>,
}

/// Builds the catalogue from `sources` into `paths`, every portrait again when `force`. The catalogue is written last,
/// and only when every portrait it lists is there: a code bundled without its file is never downloaded by the app.
///
/// # Errors
/// The leaders, set ids or release days can't be fetched, the placements can't be read, or a file can't be written.
pub async fn run<S: CatalogSource>(
    sources: Sources<'_, S>,
    paths: &Paths,
    force: Force,
    today_secs: i64,
) -> Result<Report, String> {
    let (bundled, unlisted) = fetch_catalogue(sources.api, &paths.data, today_secs).await?;
    let crops = Crops::load(&paths.data)?;
    let mut report = Report::default();
    for leader in &bundled.leaders {
        let target = paths.portraits.join(filename(&leader.code).map_err(|e| e.to_string())?);
        if force == Force::No && target.is_file() {
            continue;
        }
        match portrait(sources.pictures(&leader.code, &unlisted), &crops, &leader.code)
            .await
            .and_then(|webp| write(&target, &webp))
        {
            Ok(()) => report.written += 1,
            Err(e) => {
                tracing::error!(code = %leader.code, error = %e, "portrait failed");
                report.failed.push(leader.code.clone());
            }
        }
    }
    if !report.failed.is_empty() {
        tracing::error!(
            failed = report.failed.len(),
            path = %paths.catalogue.display(),
            "leader list not written: a portrait failed, so the list would name a leader without its file; run again"
        );
        return Ok(report);
    }
    write(
        &paths.catalogue,
        bundled.to_json().map_err(|e| e.to_string())?.as_bytes(),
    )?;
    tracing::info!(count = bundled.leaders.len(), path = %paths.catalogue.display(), "wrote the leader list");
    report.leaders = bundled.leaders.len();
    Ok(report)
}

/// The catalogue as the card API gives it today (leaders, set ids and release days) with the official leaders it
/// lacks, and those leaders' codes.
async fn fetch_catalogue(
    source: &impl CatalogSource,
    data: &Path,
    today_secs: i64,
) -> Result<(Bundled, BTreeSet<String>), String> {
    let official = official::parse(&read(data, "official_leaders.json")?)?;
    let fetch = |e: CatalogError| format!("could not build the leader list: {e}");
    let leaders = source.leaders().await.map_err(fetch)?;
    let sources = source.sources().await.map_err(fetch)?;
    let releases = source.release_dates().await.map_err(fetch)?;
    let (leaders, unlisted) = official::merge(leaders, official);
    let bundled = Bundled {
        generated: Some(stamp_from_unix(today_secs)),
        sources: sources.into_iter().collect(),
        releases,
        leaders,
    };
    Ok((bundled, unlisted))
}

/// Whether portraits already bundled are made again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Force {
    /// Only missing portraits.
    No,
    /// Every portrait.
    Yes,
}

fn read(data: &Path, name: &str) -> Result<String, String> {
    std::fs::read_to_string(data.join(name)).map_err(|e| format!("{name}: {e}"))
}

/// The placements and glyph mask.
struct Crops {
    faces: std::collections::BTreeMap<String, Vec<Face>>,
    overlays: std::collections::BTreeMap<String, overlay::Overlay>,
    glyphs: GrayImage,
}

impl Crops {
    fn load(data: &Path) -> Result<Self, String> {
        let faces = placements::parse_faces(&read(data, "portrait_crops.json")?)?;
        let overlays = placements::parse_overlays(&read(data, "portrait_overlays.json")?)?;
        let glyphs = image::open(data.join("watermark.png")).map_err(|e| format!("watermark.png: {e}"))?;
        Ok(Self {
            faces,
            overlays,
            glyphs: glyphs.to_luma8(),
        })
    }
}

async fn portrait(source: &impl CatalogSource, crops: &Crops, code: &str) -> Result<Vec<u8>, String> {
    let card = source.card_image(code).await.map_err(|e| e.to_string())?;
    let mut card = image::load_from_memory(&card)
        .map_err(|e| format!("{code}: not an image: {e}"))?
        .to_rgb8();
    if let Some(watermark) = crops.overlays.get(code) {
        card = overlay::lift(&card, watermark, Some(&crops.glyphs))?;
    }
    let faces = crops.faces.get(code).map_or(&[DEFAULT_FACE][..], Vec::as_slice);
    if !crops.faces.contains_key(code) {
        tracing::warn!(
            code,
            "no face placed: default crop used; add it to data/portrait_crops.json"
        );
    }
    let portrait = crop_image(&card, faces, SIZE).map_err(|e| e.to_string())?;
    let encoder = webp::Encoder::from_rgb(portrait.as_raw(), portrait.width(), portrait.height());
    Ok(encoder.encode(WEBP_QUALITY).to_vec())
}

/// Makes `code`'s portrait into `paths.portraits`: the default crop unless the placements have one for it.
pub(crate) async fn make_portrait(source: &impl CatalogSource, paths: &Paths, code: &str) -> Result<(), String> {
    let crops = Crops::load(&paths.data)?;
    let target = paths.portraits.join(filename(code).map_err(|e| e.to_string())?);
    let webp = portrait(source, &crops, code).await?;
    write(&target, &webp)
}

/// Writes `bytes` to `path` whole: a `.part` file first, then moved into place.
pub(crate) fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let partial = path.with_extension("part");
    std::fs::write(&partial, bytes)
        .and_then(|()| std::fs::rename(&partial, path))
        .map_err(|e| format!("{}: {e}", path.display()))
}
