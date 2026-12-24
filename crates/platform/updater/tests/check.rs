/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 03:07:35.632133
+ Revised: 	2026/12/24 10:49:10.055791
*/

//! The check: every source asked, the newest release considered, and the decision; plus the forges' answers.

#[path = "support/server.rs"]
mod server;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use proptest::prelude::*;
use semver::Version;
use server::{Reply, Server};
use timtapper_updater::check::{Copy, Status, check};
use timtapper_updater::http::{Http, Transport};
use timtapper_updater::release::{AssetLink, Release, ReleaseError, parse_github, parse_gitlab, parse_tag};
use timtapper_updater::source::{Forge, HttpSource, ReleaseSource};
use timtapper_updater::target::{Abi, Target};

const ANDROID: Target = Target::Android(Abi::X86_64);

/// A source with a canned answer that counts how often it is asked.
struct Fake {
    name: &'static str,
    answer: Result<Release, ReleaseError>,
    asked: Arc<AtomicUsize>,
}

impl ReleaseSource for Fake {
    fn name(&self) -> &'static str {
        self.name
    }

    fn latest(&self) -> Result<Release, ReleaseError> {
        self.asked.fetch_add(1, Ordering::SeqCst);
        self.answer.clone()
    }
}

/// A source whose check crashes.
struct Crashing;

impl ReleaseSource for Crashing {
    fn name(&self) -> &'static str {
        "Crashing"
    }

    fn latest(&self) -> Result<Release, ReleaseError> {
        panic!("a bug in the source")
    }
}

fn fake(name: &'static str, answer: Result<Release, ReleaseError>) -> Box<dyn ReleaseSource> {
    Box::new(Fake {
        name,
        answer,
        asked: Arc::default(),
    })
}

/// A release of `version` with the `x86_64` APK and its proof (`with` of them: 3 = all, fewer drops the last ones).
fn release(version: &str, with: usize, page: &str) -> Release {
    let name = format!("timtapper-{version}-x86_64.apk");
    let names = [name.clone(), format!("{name}.b3"), format!("{name}.minisig")];
    Release {
        version: Version::parse(version).expect("version"),
        page: page.into(),
        assets: names[..with]
            .iter()
            .map(|n| AssetLink {
                name: n.clone(),
                url: format!("https://example.test/{n}"),
            })
            .collect(),
        prerelease: false,
    }
}

/// The first offer of an `Available` status (the newest one).
fn first_offer(status: Status) -> timtapper_updater::check::Offer {
    match status {
        Status::Available(mut offers) => offers.remove(0),
        other => panic!("{other:?}"),
    }
}

fn copy(version: &str) -> Copy {
    Copy {
        target: Some(ANDROID),
        version: Version::parse(version).expect("version"),
        skipped: None,
    }
}

#[test]
fn a_newer_release_with_its_three_files_is_offered() {
    let status = check(&[fake("GitHub", Ok(release("1.6.0", 3, "gh")))], &copy("1.5.0"));
    let offer = first_offer(status);
    assert_eq!(offer.asset.name, "timtapper-1.6.0-x86_64.apk");
    assert_eq!(offer.signature.name, "timtapper-1.6.0-x86_64.apk.minisig");
}

#[test]
fn the_same_or_an_older_version_is_up_to_date() {
    for version in ["1.5.0", "1.4.9"] {
        let status = check(&[fake("GitHub", Ok(release(version, 3, "gh")))], &copy("1.5.0"));
        assert_eq!(status, Status::UpToDate, "{version}");
    }
}

#[test]
fn a_missing_file_checksum_or_signature_is_no_build() {
    for with in 0..3 {
        let status = check(&[fake("GitHub", Ok(release("1.6.0", with, "gh")))], &copy("1.5.0"));
        assert_eq!(status, Status::NoBuild(Version::new(1, 6, 0)), "{with} of 3 files");
    }
}

#[test]
fn a_skipped_version_stays_quiet_until_a_newer_one() {
    let mut skipping = copy("1.5.0");
    skipping.skipped = Some(Version::new(1, 6, 0));
    let quiet = check(&[fake("GitHub", Ok(release("1.6.0", 3, "gh")))], &skipping);
    assert_eq!(quiet, Status::Skipped(Version::new(1, 6, 0)));
    let newer = check(&[fake("GitHub", Ok(release("1.6.1", 3, "gh")))], &skipping);
    assert!(matches!(newer, Status::Available(_)), "{newer:?}");
}

#[test]
fn a_pre_release_is_offered_only_to_a_pre_release() {
    let mut pre = release("1.6.0-rc.1", 3, "gh");
    pre.prerelease = true;
    assert_eq!(
        check(&[fake("GitHub", Ok(pre.clone()))], &copy("1.5.0")),
        Status::UpToDate
    );
    assert!(matches!(
        check(&[fake("GitHub", Ok(pre))], &copy("1.6.0-beta.1")),
        Status::Available(_)
    ));
}

#[test]
fn a_pre_release_on_one_forge_never_hides_the_stable_one_on_the_other() {
    let mut pre = release("1.7.0-rc.1", 3, "gh");
    pre.prerelease = true;
    let status = check(
        &[fake("GitHub", Ok(pre)), fake("GitLab", Ok(release("1.6.0", 3, "gl")))],
        &copy("1.5.0"),
    );
    let offer = first_offer(status);
    assert_eq!(offer.asset.name, "timtapper-1.6.0-x86_64.apk");
}

#[test]
fn one_source_down_either_way_leaves_the_other() {
    let down = || Err(ReleaseError::Status(503));
    for sources in [
        vec![fake("GitHub", down()), fake("GitLab", Ok(release("1.6.0", 3, "gl")))],
        vec![fake("GitHub", Ok(release("1.6.0", 3, "gh"))), fake("GitLab", down())],
    ] {
        assert!(matches!(check(&sources, &copy("1.5.0")), Status::Available(_)));
    }
}

#[test]
fn the_newest_wins_and_a_tie_goes_to_the_first() {
    let newer_second = [
        fake("GitHub", Ok(release("1.6.0", 3, "gh"))),
        fake("GitLab", Ok(release("1.6.1", 3, "gl"))),
    ];
    let offer = first_offer(check(&newer_second, &copy("1.5.0")));
    assert_eq!(offer.release.page, "gl");
    let tie = [
        fake("GitHub", Ok(release("1.6.0", 3, "gh"))),
        fake("GitLab", Ok(release("1.6.0", 3, "gl"))),
    ];
    let offer = first_offer(check(&tie, &copy("1.5.0")));
    assert_eq!(offer.release.page, "gh");
}

#[test]
fn a_tie_skips_a_source_still_missing_files_for_one_that_has_them() {
    let first_incomplete = [
        fake("GitHub", Ok(release("1.6.0", 1, "gh"))),
        fake("GitLab", Ok(release("1.6.0", 3, "gl"))),
    ];
    let offer = first_offer(check(&first_incomplete, &copy("1.5.0")));
    assert_eq!(offer.release.page, "gl");
    let both_incomplete = [
        fake("GitHub", Ok(release("1.6.0", 2, "gh"))),
        fake("GitLab", Ok(release("1.6.0", 1, "gl"))),
    ];
    assert_eq!(
        check(&both_incomplete, &copy("1.5.0")),
        Status::NoBuild(Version::new(1, 6, 0))
    );
}

#[test]
fn both_down_reports_both_reasons_in_order_and_a_crash_counts_as_down() {
    let sources = [
        fake("GitHub", Err(ReleaseError::Status(429))),
        Box::new(Crashing) as Box<dyn ReleaseSource>,
    ];
    assert_eq!(
        check(&sources, &copy("1.5.0")),
        Status::Failed(vec![
            ("GitHub".into(), "the server answered 429".into()),
            ("Crashing".into(), "the check crashed".into()),
        ])
    );
}

#[test]
fn a_build_from_source_asks_nobody() {
    let asked = Arc::new(AtomicUsize::new(0));
    let source: Box<dyn ReleaseSource> = Box::new(Fake {
        name: "GitHub",
        answer: Ok(release("9.0.0", 3, "gh")),
        asked: asked.clone(),
    });
    let mut from_source = copy("1.5.0");
    from_source.target = None;
    assert_eq!(check(&[source], &from_source), Status::SourceBuild);
    assert_eq!(asked.load(Ordering::SeqCst), 0);
}

#[test]
fn a_copy_something_else_updates_asks_nobody() {
    for target in [Target::AndroidPlay, Target::Web] {
        let asked = Arc::new(AtomicUsize::new(0));
        let source: Box<dyn ReleaseSource> = Box::new(Fake {
            name: "GitHub",
            answer: Ok(release("9.0.0", 3, "gh")),
            asked: asked.clone(),
        });
        let mut elsewhere = copy("1.5.0");
        elsewhere.target = Some(target);
        assert_eq!(check(&[source], &elsewhere), Status::UpdatedElsewhere, "{target}");
        assert_eq!(asked.load(Ordering::SeqCst), 0, "{target} made a request");
    }
}

#[test]
fn githubs_answer_is_read() {
    let release = parse_github(include_str!("golden/github_latest.json")).expect("read");
    assert_eq!(release.version, Version::new(1, 6, 0));
    assert_eq!(release.page, "https://github.com/Ran-n/timtapper/releases/tag/v1.6.0");
    assert_eq!(release.assets.len(), 2);
    assert!(release.assets[0].url.ends_with("portable.exe"));
}

#[test]
fn gitlabs_answer_is_read_preferring_the_direct_url() {
    let release = parse_gitlab(include_str!("golden/gitlab_latest.json")).expect("read");
    assert_eq!(release.page, "https://gitlab.com/Ran-n/timtapper/-/releases/v1.6.0");
    assert!(release.assets[0].url.contains("/downloads/"), "direct_asset_url first");
    assert!(
        release.assets[1].url.contains("package_files"),
        "url when there is no direct one"
    );
}

#[test]
fn bad_tags_and_missing_fields_are_named() {
    assert_eq!(parse_tag("v1.6"), Err(ReleaseError::BadTag("v1.6".into())));
    assert_eq!(parse_tag("1.6.0"), Ok(Version::new(1, 6, 0)));
    assert_eq!(parse_github("{}"), Err(ReleaseError::MissingField("assets")));
    assert_eq!(
        parse_github(r#"{"assets": [], "html_url": "x"}"#),
        Err(ReleaseError::MissingField("tag_name"))
    );
    assert_eq!(
        parse_gitlab(r#"{"tag_name": "v1.0.0"}"#),
        Err(ReleaseError::MissingField("assets.links"))
    );
    assert!(matches!(parse_github("not json"), Err(ReleaseError::Unreadable(_))));
}

#[test]
fn the_http_sources_read_both_forges_and_send_nothing_identifying() {
    let server = Server::start();
    server.route("/gh", Reply::ok(include_str!("golden/github_latest.json")));
    server.route("/gl", Reply::ok(include_str!("golden/gitlab_latest.json")));
    let http = Http::new(Transport::AllowHttp);
    let github = HttpSource::new(Forge::GitHub, server.url("/gh"), http.clone());
    let gitlab = HttpSource::new(Forge::GitLab, server.url("/gl"), http);
    assert_eq!(github.latest().map(|r| r.version), Ok(Version::new(1, 6, 0)));
    assert_eq!(gitlab.latest().map(|r| r.version), Ok(Version::new(1, 6, 0)));
    assert_eq!((server.hits("/gh"), server.hits("/gl")), (1, 1));
}

#[test]
fn an_error_status_and_an_oversized_answer_are_named() {
    let server = Server::start();
    server.route("/down", Reply::status(503));
    server.route("/huge", Reply::ok(vec![b' '; (1 << 20) + 10]));
    let http = Http::new(Transport::AllowHttp);
    let down = HttpSource::new(Forge::GitHub, server.url("/down"), http.clone());
    let huge = HttpSource::new(Forge::GitHub, server.url("/huge"), http);
    assert_eq!(down.latest(), Err(ReleaseError::Status(503)));
    assert_eq!(huge.latest(), Err(ReleaseError::TooLarge));
}

#[test]
fn plain_http_is_refused_for_the_real_sources() {
    let server = Server::start();
    server.route("/gh", Reply::ok(include_str!("golden/github_latest.json")));
    let strict = HttpSource::new(Forge::GitHub, server.url("/gh"), Http::new(Transport::HttpsOnly));
    assert_eq!(
        strict.latest(),
        Err(ReleaseError::Network("the server didn't use HTTPS".into()))
    );
    assert_eq!(server.hits("/gh"), 0);
}

proptest! {
    #[test]
    fn a_pre_release_is_offered_exactly_when_newer_and_the_copy_runs_one(
        (a, b, c) in (0u64..3, 0u64..3, 0u64..3),
        candidate_pre in any::<bool>(),
        running_pre in any::<bool>(),
    ) {
        let candidate = if candidate_pre { format!("1.{b}.{c}-rc.1") } else { format!("1.{b}.{c}") };
        let running = if running_pre { format!("1.{a}.0-beta.1") } else { format!("1.{a}.0") };
        let mut offered = release(&candidate, 3, "gh");
        offered.prerelease = candidate_pre;
        let status = check(&[fake("GitHub", Ok(offered))], &copy(&running));
        let newer = Version::parse(&candidate).expect("v") > Version::parse(&running).expect("v");
        let expected = newer && (!candidate_pre || running_pre);
        prop_assert_eq!(matches!(status, Status::Available(_)), expected, "{} over {}", candidate, running);
    }
}

#[test]
fn a_pre_release_tag_or_flag_makes_a_pre_release() {
    let github = |tag: &str, flag: bool| {
        parse_github(&format!(
            r#"{{"tag_name": "{tag}", "html_url": "x", "assets": [], "prerelease": {flag}}}"#
        ))
        .expect("read")
        .prerelease
    };
    assert!(!github("v1.7.0", false));
    assert!(github("v1.7.0-rc.1", false), "the tag says so though the flag doesn't");
    assert!(github("v1.7.0", true));
    let gitlab = |tag: &str, flag: bool| {
        parse_gitlab(&format!(
            r#"{{"tag_name": "{tag}", "upcoming_release": {flag}, "assets": {{"links": []}}, "_links": {{"self": "x"}}}}"#
        ))
        .expect("read")
        .prerelease
    };
    assert!(!gitlab("v1.7.0", false));
    assert!(gitlab("v1.7.0-rc.1", false), "the tag says so though the flag doesn't");
    assert!(gitlab("v1.7.0", true));
}

/// The pages of every offer, in the order offered.
fn pages(status: Status) -> Vec<String> {
    match status {
        Status::Available(offers) => offers.into_iter().map(|offer| offer.release.page).collect(),
        other => panic!("{other:?}"),
    }
}

#[test]
fn every_verified_offer_is_listed_newest_first_and_a_tie_keeps_the_forges_order() {
    let newer_second = [
        fake("GitHub", Ok(release("1.6.0", 3, "gh"))),
        fake("GitLab", Ok(release("1.6.1", 3, "gl"))),
    ];
    assert_eq!(pages(check(&newer_second, &copy("1.5.0"))), ["gl", "gh"]);
    let tie = [
        fake("GitHub", Ok(release("1.6.0", 3, "gh"))),
        fake("GitLab", Ok(release("1.6.0", 3, "gl"))),
    ];
    assert_eq!(pages(check(&tie, &copy("1.5.0"))), ["gh", "gl"]);
}

#[test]
fn a_newer_release_without_its_files_leaves_the_older_complete_one_offered() {
    let sources = [
        fake("GitHub", Ok(release("1.7.0", 1, "gh"))),
        fake("GitLab", Ok(release("1.6.0", 3, "gl"))),
    ];
    assert_eq!(pages(check(&sources, &copy("1.5.0"))), ["gl"]);
}

#[test]
fn when_no_offer_is_complete_the_newest_releases_answer_is_shown() {
    let sources = [
        fake("GitHub", Ok(release("1.7.0", 2, "gh"))),
        fake("GitLab", Ok(release("1.6.0", 2, "gl"))),
    ];
    assert_eq!(check(&sources, &copy("1.5.0")), Status::NoBuild(Version::new(1, 7, 0)));
}
