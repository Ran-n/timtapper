/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 02:05:28.361556
+ Revised: 	2026/12/24 10:49:09.989229
*/

//! The check: every source asked at once, the newest release any of them reports considered, and the decision.

use semver::Version;

use crate::release::{AssetLink, Release, ReleaseError};
use crate::source::ReleaseSource;
use crate::target::{Asset, Target};

/// An update this copy can install: the release and its three files for this target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    /// The release.
    pub release: Release,
    /// The file to install.
    pub asset: AssetLink,
    /// Its `.b3`.
    pub checksum: AssetLink,
    /// Its `.minisig`.
    pub signature: AssetLink,
}

/// What a check found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    /// A build from source: nobody is asked.
    SourceBuild,
    /// A copy something else updates (Google Play, the web's service worker): nobody is asked.
    UpdatedElsewhere,
    /// Nothing newer (that this copy takes).
    UpToDate,
    /// Newer releases with this target's file, checksum and signature, newest first (a tie keeps the forges' order).
    /// Never empty: the first is offered, the rest are the fallbacks when it doesn't verify.
    Available(Vec<Offer>),
    /// Newer, but this target's file, checksum or signature is missing: never offered unsigned.
    NoBuild(Version),
    /// Newer, but the person chose to skip this version (or a newer one).
    Skipped(Version),
    /// Every source failed: each one's name and reason, in order.
    Failed(Vec<(String, String)>),
}

/// What the check needs to know about this copy.
#[derive(Debug, Clone)]
pub struct Copy {
    /// Its release target; `None` for a build from source.
    pub target: Option<Target>,
    /// The version it runs.
    pub version: Version,
    /// The version the person skipped, if any.
    pub skipped: Option<Version>,
}

/// Asks every source at once and decides.
#[must_use]
pub fn check(sources: &[Box<dyn ReleaseSource>], copy: &Copy) -> Status {
    let Some(target) = copy.target else {
        return Status::SourceBuild;
    };
    let Some(file) = target.update_asset() else {
        return Status::UpdatedElsewhere;
    };
    let mut failures = Vec::new();
    let mut releases = Vec::new();
    for (name, answer) in ask_all(sources) {
        match answer {
            Ok(release) => releases.push(release),
            Err(reason) => {
                tracing::warn!(target: "timtapper::update", source = %name, %reason, "a source couldn't be checked");
                failures.push((name, reason.to_string()));
            }
        }
    }
    if releases.is_empty() {
        return Status::Failed(failures);
    }
    // only releases this copy may take: a prerelease on one forge never hides the stable one on the other
    let takes_prereleases = !copy.version.pre.is_empty();
    releases.retain(|r| !r.prerelease || takes_prereleases);
    decide_all(releases, file, copy)
}

/// Every release's decision: the offers that verify, newest first, or else the newest release's own answer.
fn decide_all(releases: Vec<Release>, file: Asset, copy: &Copy) -> Status {
    let Some(newest) = releases.iter().map(|r| r.version.clone()).max() else {
        return Status::UpToDate;
    };
    let mut offers = Vec::new();
    // the newest version's first answer: a forge still uploading its files doesn't hide a complete one
    let mut newest_answer = None;
    for release in releases {
        let is_newest = release.version == newest;
        match decide(release, file, copy) {
            Status::Available(mut found) => offers.append(&mut found),
            answer if is_newest && newest_answer.is_none() => newest_answer = Some(answer),
            _ => {}
        }
    }
    if offers.is_empty() {
        return newest_answer.unwrap_or(Status::UpToDate);
    }
    // a stable sort: the same version from both forges keeps the forges' order
    offers.sort_by_key(|offer| std::cmp::Reverse(offer.release.version.clone()));
    Status::Available(offers)
}

/// Each source's answer, in the sources' order; a source whose thread crashed counts as failed.
fn ask_all(sources: &[Box<dyn ReleaseSource>]) -> Vec<(String, Result<Release, ReleaseError>)> {
    std::thread::scope(|scope| {
        let handles: Vec<_> = sources
            .iter()
            .map(|source| {
                let handle = std::thread::Builder::new()
                    .name(format!("timtapper-update-{}", source.name().to_lowercase()))
                    .spawn_scoped(scope, || source.latest());
                (source.name().to_owned(), handle)
            })
            .collect();
        handles
            .into_iter()
            .map(|(name, handle)| {
                let answer = match handle {
                    Ok(handle) => handle
                        .join()
                        .unwrap_or_else(|_| Err(ReleaseError::Network("the check crashed".into()))),
                    Err(e) => Err(ReleaseError::Network(format!("no thread for the check ({e})"))),
                };
                (name, answer)
            })
            .collect()
    })
}

fn decide(release: Release, file: Asset, copy: &Copy) -> Status {
    let takes_prereleases = !copy.version.pre.is_empty();
    if release.version <= copy.version || (release.prerelease && !takes_prereleases) {
        return Status::UpToDate;
    }
    if copy.skipped.as_ref().is_some_and(|s| *s >= release.version) {
        return Status::Skipped(release.version);
    }
    let name = file.file_name(&release.version.to_string());
    let files = (
        release.asset(&name).cloned(),
        release.asset(&format!("{name}.b3")).cloned(),
        release.asset(&format!("{name}.minisig")).cloned(),
    );
    match files {
        (Some(asset), Some(checksum), Some(signature)) => Status::Available(vec![Offer {
            release,
            asset,
            checksum,
            signature,
        }]),
        _ => Status::NoBuild(release.version),
    }
}
