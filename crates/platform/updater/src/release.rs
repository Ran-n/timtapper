/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 02:05:27.995729
+ Revised: 	2026/12/06 03:07:36.294128
*/

//! A published release as a forge reports it, and the readers of GitHub's and GitLab's answers.

use semver::Version;
use serde_json::Value;

/// A release: its version, its page, its files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    /// The version, from the tag (`v1.6.0` or `1.6.0`).
    pub version: Version,
    /// The release's web page.
    pub page: String,
    /// Its files.
    pub assets: Vec<AssetLink>,
    /// Marked as a pre-release by the forge (or by a pre-release version).
    pub prerelease: bool,
}

/// A file of a release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetLink {
    /// Its file name.
    pub name: String,
    /// Where to download it.
    pub url: String,
}

impl Release {
    /// The file named `name`, if the release has it.
    #[must_use]
    pub fn asset(&self, name: &str) -> Option<&AssetLink> {
        self.assets.iter().find(|a| a.name == name)
    }
}

/// Why a forge's answer gave no release, as the short reason Settings shows.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ReleaseError {
    /// The request didn't complete (a short reason, never a URL or header).
    #[error("{0}")]
    Network(String),
    /// The server answered something other than 200.
    #[error("the server answered {0}")]
    Status(u16),
    /// The answer was over its size cap.
    #[error("the answer was too large")]
    TooLarge,
    /// The answer isn't the JSON expected.
    #[error("the answer couldn't be read ({0})")]
    Unreadable(String),
    /// A field the release needs is missing.
    #[error("the answer has no {0}")]
    MissingField(&'static str),
    /// The tag isn't a version.
    #[error("the tag {0} isn't a version")]
    BadTag(String),
}

/// The version a tag names: `v1.6.0` or `1.6.0`, any semver.
///
/// # Errors
/// [`ReleaseError::BadTag`] when it names none.
pub fn parse_tag(tag: &str) -> Result<Version, ReleaseError> {
    let bare = tag.strip_prefix('v').unwrap_or(tag);
    Version::parse(bare).map_err(|_| ReleaseError::BadTag(tag.into()))
}

fn json(text: &str) -> Result<Value, ReleaseError> {
    serde_json::from_str(text).map_err(|e| ReleaseError::Unreadable(e.to_string()))
}

fn text<'a>(value: &'a Value, field: &'static str) -> Result<&'a str, ReleaseError> {
    value
        .get(field)
        .and_then(Value::as_str)
        .ok_or(ReleaseError::MissingField(field))
}

/// A release whose version comes from `tag`; a pre-release version makes it a pre-release.
fn release(tag: &str, page: &str, assets: Vec<AssetLink>) -> Result<Release, ReleaseError> {
    let version = parse_tag(tag)?;
    Ok(Release {
        prerelease: !version.pre.is_empty(),
        version,
        page: page.into(),
        assets,
    })
}

/// A release from GitHub's `releases/latest` answer.
///
/// # Errors
/// [`ReleaseError`] naming the missing field or the unreadable part.
pub fn parse_github(answer: &str) -> Result<Release, ReleaseError> {
    let value = json(answer)?;
    let assets = value
        .get("assets")
        .and_then(Value::as_array)
        .ok_or(ReleaseError::MissingField("assets"))?
        .iter()
        .map(|a| {
            Ok(AssetLink {
                name: text(a, "name")?.into(),
                url: text(a, "browser_download_url")?.into(),
            })
        })
        .collect::<Result<_, ReleaseError>>()?;
    let mut release = release(text(&value, "tag_name")?, text(&value, "html_url")?, assets)?;
    release.prerelease |= value.get("prerelease").and_then(Value::as_bool).unwrap_or(false);
    Ok(release)
}

/// A release from GitLab's `releases/permalink/latest` answer.
///
/// # Errors
/// [`ReleaseError`] naming the missing field or the unreadable part.
pub fn parse_gitlab(answer: &str) -> Result<Release, ReleaseError> {
    let value = json(answer)?;
    let links = value
        .get("assets")
        .and_then(|a| a.get("links"))
        .and_then(Value::as_array)
        .ok_or(ReleaseError::MissingField("assets.links"))?;
    let assets = links
        .iter()
        .map(|link| {
            let url = link
                .get("direct_asset_url")
                .and_then(Value::as_str)
                .map_or_else(|| text(link, "url"), Ok)?;
            Ok(AssetLink {
                name: text(link, "name")?.into(),
                url: url.into(),
            })
        })
        .collect::<Result<_, ReleaseError>>()?;
    let page = value
        .get("_links")
        .and_then(|l| l.get("self"))
        .and_then(Value::as_str)
        .ok_or(ReleaseError::MissingField("_links.self"))?;
    let mut release = release(text(&value, "tag_name")?, page, assets)?;
    release.prerelease |= value.get("upcoming_release").and_then(Value::as_bool).unwrap_or(false);
    Ok(release)
}
