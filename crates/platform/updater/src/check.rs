/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 02:05:28.361556
+ Revised: 	2026/12/06 02:32:20.222246
*/

//! The check: every source asked at once, the newest release any of them reports considered, and the decision.

use semver::Version;

use crate::release::{AssetLink, Release, ReleaseError};
use crate::source::ReleaseSource;
use crate::target::Target;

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
    /// Nothing newer (that this copy takes).
    UpToDate,
    /// A newer release with this target's file, checksum and signature.
    Available(Box<Offer>),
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
    let answers = ask_all(sources);
    let mut failures = Vec::new();
    let mut newest: Option<Release> = None;
    for (name, answer) in answers {
        match answer {
            Ok(release) if newest.as_ref().is_none_or(|n| release.version > n.version) => newest = Some(release),
            Ok(_) => {}
            Err(reason) => failures.push((name, reason.to_string())),
        }
    }
    match newest {
        Some(release) => decide(release, target, copy),
        None => Status::Failed(failures),
    }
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

fn decide(release: Release, target: Target, copy: &Copy) -> Status {
    let takes_prereleases = !copy.version.pre.is_empty();
    if release.version <= copy.version || (release.prerelease && !takes_prereleases) {
        return Status::UpToDate;
    }
    if copy.skipped.as_ref().is_some_and(|s| *s >= release.version) {
        return Status::Skipped(release.version);
    }
    let Some(asset) = target.update_asset() else {
        return Status::UpToDate; // the web build: its service worker updates it
    };
    let name = asset.file_name(&release.version.to_string());
    let files = (
        release.asset(&name).cloned(),
        release.asset(&format!("{name}.b3")).cloned(),
        release.asset(&format!("{name}.minisig")).cloned(),
    );
    match files {
        (Some(asset), Some(checksum), Some(signature)) => Status::Available(Box::new(Offer {
            release,
            asset,
            checksum,
            signature,
        })),
        _ => Status::NoBuild(release.version),
    }
}
