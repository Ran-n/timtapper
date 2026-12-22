/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 03:07:35.702133
+ Revised: 	2026/12/22 19:31:16.141736
*/

//! The verified download against the fixture server: what is accepted, and every refusal, before a byte of the
//! file is asked for where the spec says so, with nothing left behind.

#[path = "support/server.rs"]
mod server;

use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use semver::Version;
use server::{Reply, Server};
use timtapper_updater::check::Offer;
use timtapper_updater::download::{Download, DownloadError, Limits, Verified};
use timtapper_updater::fallback::first_accepted;
use timtapper_updater::http::{Http, Transport};
use timtapper_updater::release::{AssetLink, Release};
use timtapper_updater::signature::hashes::{self, b3_line};
use timtapper_updater::signature::minisign::{SignatureError, Statement, sign};
use timtapper_updater::signature::{PublicKey, SecretKey, to_hex};

const NAME: &str = "timtapper-1.6.0-x86_64.apk";
const BYTES: &[u8] = b"the new release's bytes";

fn key(seed: u8) -> SecretKey {
    SecretKey::from_hex(&to_hex(&[seed; 32])).expect("a key")
}

fn statement(version: &str, file: &str, bytes: &[u8]) -> Statement {
    Statement {
        version: version.into(),
        file: file.into(),
        blake3: hashes::of(bytes).blake3,
    }
}

/// A server serving the file, its `.b3` and a `.minisig` by `secret` for (`version`, `file`, `bytes`).
fn serving(secret: &SecretKey, signed: &Statement, signed_bytes: &[u8]) -> Server {
    let server = Server::start();
    server.route(&format!("/{NAME}"), Reply::ok(BYTES));
    server.route(
        &format!("/{NAME}.b3"),
        Reply::ok(b3_line(&hashes::of(BYTES).blake3, NAME)),
    );
    let text = sign(secret, &hashes::of(signed_bytes).blake2b, signed).expect("signed");
    server.route(&format!("/{NAME}.minisig"), Reply::ok(text));
    server
}

fn offer(server: &Server) -> Offer {
    let link = |name: String| AssetLink {
        url: server.url(&format!("/{name}")),
        name,
    };
    Offer {
        release: Release {
            version: Version::new(1, 6, 0),
            page: server.url("/page"),
            assets: vec![],
            prerelease: false,
        },
        asset: link(NAME.into()),
        checksum: link(format!("{NAME}.b3")),
        signature: link(format!("{NAME}.minisig")),
    }
}

struct Run {
    folder: tempfile::TempDir,
    http: Http,
    keys: Vec<PublicKey>,
    limits: Limits,
    cancelled: bool,
}

impl Run {
    fn new(trusted: &SecretKey) -> Self {
        Self {
            folder: tempfile::tempdir().expect("dir"),
            http: Http::new(Transport::AllowHttp),
            keys: vec![trusted.public()],
            limits: Limits::RELEASE,
            cancelled: false,
        }
    }

    fn go(&self, server: &Server) -> Result<std::path::PathBuf, DownloadError> {
        self.fetch(&offer(server)).map(|verified| verified.path)
    }

    /// One offer's download, as the install tries each offer.
    fn fetch(&self, offer: &Offer) -> Result<Verified, DownloadError> {
        let download = Download {
            http: &self.http,
            keys: &self.keys,
            folder: self.folder.path(),
            cancel: Arc::new(AtomicBool::new(self.cancelled)),
            limits: self.limits,
        };
        download.run(offer, &mut |_, _| {})
    }

    fn left_behind(&self) -> usize {
        std::fs::read_dir(self.folder.path()).map_or(0, Iterator::count)
    }
}

#[test]
fn a_genuine_release_is_downloaded_and_verified() {
    let secret = key(1);
    let server = serving(&secret, &statement("1.6.0", NAME, BYTES), BYTES);
    let run = Run::new(&secret);
    let path = run.go(&server).expect("verified");
    assert_eq!(std::fs::read(path).expect("read"), BYTES);
}

/// A refusal case: what it is, the server set up for it, and the error expected.
type Case = (&'static str, Server, Box<dyn Fn(&DownloadError) -> bool>);

/// Each case is refused before the file itself is asked for, and leaves nothing behind.
fn refused_before_the_file(secret: &SecretKey, cases: Vec<Case>) {
    for (what, server, expected) in cases {
        let run = Run::new(secret);
        let refused = run.go(&server).expect_err(what);
        assert!(expected(&refused), "{what}: {refused:?}");
        assert_eq!(server.hits(&format!("/{NAME}")), 0, "{what}: the file was asked for");
        assert_eq!(run.left_behind(), 0, "{what}");
    }
}

/// The genuine release's server, with one route answering `reply` instead.
fn with_route(secret: &SecretKey, route: &str, reply: Reply) -> Server {
    let server = serving(secret, &statement("1.6.0", NAME, BYTES), BYTES);
    server.route(&format!("/{NAME}{route}"), reply);
    server
}

#[test]
fn a_signature_for_something_else_never_asks_for_the_file() {
    let secret = key(1);
    let other_file = statement("1.6.0", "timtapper-1.6.0-arm64-v8a.apk", BYTES);
    refused_before_the_file(
        &secret,
        vec![
            (
                "a stranger's signature",
                serving(&key(9), &statement("1.6.0", NAME, BYTES), BYTES),
                Box::new(|e| *e == DownloadError::Signature(SignatureError::NotSigned)),
            ),
            (
                "another version's signature",
                serving(&secret, &statement("1.5.9", NAME, BYTES), BYTES),
                Box::new(|e| matches!(e, DownloadError::Signature(SignatureError::OtherStatement(_)))),
            ),
            (
                "another file's signature",
                serving(&secret, &other_file, BYTES),
                Box::new(|e| matches!(e, DownloadError::Signature(SignatureError::OtherStatement(_)))),
            ),
        ],
    );
}

#[test]
fn a_broken_or_missing_proof_never_asks_for_the_file() {
    let secret = key(1);
    refused_before_the_file(
        &secret,
        vec![
            (
                "a malformed checksum",
                with_route(&secret, ".b3", Reply::ok("not a hash")),
                Box::new(|e| matches!(e, DownloadError::Checksum(_))),
            ),
            (
                "a missing signature",
                with_route(&secret, ".minisig", Reply::status(404)),
                Box::new(|e| *e == DownloadError::Network("the server answered 404".into())),
            ),
            (
                "an unreadable signature",
                with_route(&secret, ".minisig", Reply::ok("an old-format hex signature")),
                Box::new(|e| matches!(e, DownloadError::Signature(SignatureError::Unreadable(_)))),
            ),
        ],
    );
}

#[test]
fn a_right_statement_over_other_bytes_is_refused_after_the_download() {
    let secret = key(1);
    let server = serving(&secret, &statement("1.6.0", NAME, BYTES), b"other bytes");
    let run = Run::new(&secret);
    assert_eq!(
        run.go(&server),
        Err(DownloadError::Signature(SignatureError::OtherBytes))
    );
    assert_eq!(run.left_behind(), 0);
}

#[test]
fn bytes_that_dont_match_the_checksum_are_deleted() {
    let secret = key(1);
    let server = serving(&secret, &statement("1.6.0", NAME, BYTES), BYTES);
    server.route(&format!("/{NAME}"), Reply::ok(b"tampered on the way".to_vec()));
    let run = Run::new(&secret);
    assert_eq!(run.go(&server), Err(DownloadError::Mismatch));
    assert_eq!(run.left_behind(), 0);
}

#[test]
fn too_large_declared_or_received_and_too_slow_are_stopped() {
    let secret = key(1);
    let small = Limits {
        max_size: 10,
        ..Limits::RELEASE
    };
    let declared = serving(&secret, &statement("1.6.0", NAME, BYTES), BYTES);
    let mut run = Run::new(&secret);
    run.limits = small;
    assert_eq!(run.go(&declared), Err(DownloadError::TooLarge));

    let undeclared = serving(&secret, &statement("1.6.0", NAME, BYTES), BYTES);
    undeclared.route(
        &format!("/{NAME}"),
        Reply {
            declared: Some(5),
            ..Reply::ok(BYTES)
        },
    );
    assert!(run.go(&undeclared).is_err(), "more than declared is never kept");
    assert_eq!(run.left_behind(), 0);

    let slow = serving(&secret, &statement("1.6.0", NAME, BYTES), BYTES);
    slow.route(
        &format!("/{NAME}"),
        Reply {
            pace: Some(Duration::from_millis(1500)),
            ..Reply::ok(BYTES)
        },
    );
    run.limits = Limits {
        idle: Duration::from_millis(300),
        ..Limits::RELEASE
    };
    assert_eq!(run.go(&slow), Err(DownloadError::TooSlow));
    assert_eq!(run.left_behind(), 0);
}

#[test]
fn a_truncated_body_and_a_cancel_leave_nothing() {
    let secret = key(1);
    let truncated = serving(&secret, &statement("1.6.0", NAME, BYTES), BYTES);
    truncated.route(
        &format!("/{NAME}"),
        Reply {
            declared: Some(4096),
            ..Reply::ok(BYTES)
        },
    );
    let mut run = Run::new(&secret);
    assert!(run.go(&truncated).is_err());
    assert_eq!(run.left_behind(), 0);

    let server = serving(&secret, &statement("1.6.0", NAME, BYTES), BYTES);
    run.cancelled = true;
    assert_eq!(run.go(&server), Err(DownloadError::Cancelled));
    assert_eq!(run.left_behind(), 0);
}

#[test]
fn a_file_exactly_the_largest_size_is_accepted_and_its_progress_counted() {
    let secret = key(1);
    let server = serving(&secret, &statement("1.6.0", NAME, BYTES), BYTES);
    let mut run = Run::new(&secret);
    run.limits = Limits {
        max_size: BYTES.len() as u64,
        ..Limits::RELEASE
    };
    let download = Download {
        http: &run.http,
        keys: &run.keys,
        folder: run.folder.path(),
        cancel: Arc::new(AtomicBool::new(false)),
        limits: run.limits,
    };
    let mut seen = Vec::new();
    download
        .run(&offer(&server), &mut |done, of| seen.push((done, of)))
        .expect("the largest size is allowed");
    let size = BYTES.len() as u64;
    assert_eq!(seen.last(), Some(&(size, Some(size))));
    run.limits.max_size = size;
    server.route(
        &format!("/{NAME}"),
        Reply {
            no_length: true,
            ..Reply::ok(BYTES)
        },
    );
    run.go(&server).expect("undeclared, at the largest size");
}

#[test]
fn an_undeclared_body_past_the_largest_size_is_stopped() {
    let secret = key(1);
    let server = serving(&secret, &statement("1.6.0", NAME, BYTES), BYTES);
    server.route(
        &format!("/{NAME}"),
        Reply {
            no_length: true,
            ..Reply::ok(BYTES)
        },
    );
    let mut run = Run::new(&secret);
    run.limits = Limits {
        max_size: 10,
        ..Limits::RELEASE
    };
    assert_eq!(run.go(&server), Err(DownloadError::TooLarge));
    assert_eq!(run.left_behind(), 0);
}

#[test]
fn a_download_past_its_whole_time_is_stopped() {
    let secret = key(1);
    let server = serving(&secret, &statement("1.6.0", NAME, BYTES), BYTES);
    server.route(
        &format!("/{NAME}"),
        Reply {
            pace: Some(Duration::from_millis(20)),
            ..Reply::ok(BYTES)
        },
    );
    let mut run = Run::new(&secret);
    run.limits = Limits {
        whole: Duration::from_nanos(1),
        ..Limits::RELEASE
    };
    assert_eq!(run.go(&server), Err(DownloadError::TooSlow));
    assert_eq!(run.left_behind(), 0);
}

#[test]
fn a_text_answer_may_be_exactly_its_cap() {
    let server = Server::start();
    server.route("/notes", Reply::ok("12345"));
    let http = Http::new(Transport::AllowHttp);
    assert_eq!(
        http.text(&server.url("/notes"), "text/plain", 5).expect("at the cap"),
        "12345"
    );
    assert!(http.text(&server.url("/notes"), "text/plain", 4).is_err(), "past it");
}

#[test]
fn a_failed_secure_connection_says_so() {
    assert_eq!(
        timtapper_updater::http::reason(&ureq::Error::Tls("bad certificate")),
        "the secure connection failed"
    );
}

/// What the install sets aside and moves on from: the refusals of the signature and of the hash.
fn refused_offer(error: &DownloadError) -> bool {
    matches!(error, DownloadError::Mismatch | DownloadError::Signature(_))
}

#[test]
fn a_forged_newer_offer_is_set_aside_and_the_genuine_one_is_installed() {
    let secret = key(1);
    let forged = serving(&key(2), &statement("1.6.0", NAME, BYTES), BYTES);
    let genuine = serving(&secret, &statement("1.6.0", NAME, BYTES), BYTES);
    let run = Run::new(&secret);
    let offers = [offer(&forged), offer(&genuine)];
    let (index, verified) = first_accepted(&offers, |o| run.fetch(o), refused_offer)
        .expect("there are offers")
        .expect("the genuine one verified");
    assert_eq!(index, 1);
    assert_eq!(std::fs::read(verified.path).expect("read"), BYTES);
    assert_eq!(forged.hits(&format!("/{NAME}")), 0, "the forged file was asked for");
    assert_eq!(run.left_behind(), 1, "only the genuine file is kept");
}

#[test]
fn when_every_offer_is_forged_the_signature_error_is_returned_and_nothing_is_kept() {
    let secret = key(1);
    let forged = serving(&key(2), &statement("1.6.0", NAME, BYTES), BYTES);
    let also_forged = serving(&key(3), &statement("1.6.0", NAME, BYTES), BYTES);
    let run = Run::new(&secret);
    let offers = [offer(&forged), offer(&also_forged)];
    let outcome = first_accepted(&offers, |o| run.fetch(o), refused_offer).expect("there are offers");
    assert!(matches!(outcome, Err(DownloadError::Signature(_))), "{outcome:?}");
    assert_eq!(forged.hits(&format!("/{NAME}")), 0);
    assert_eq!(also_forged.hits(&format!("/{NAME}")), 0);
    assert_eq!(run.left_behind(), 0);
}

#[test]
fn a_network_failure_ends_the_search_without_trying_the_next_offer() {
    let secret = key(1);
    let unreachable = Server::start();
    let genuine = serving(&secret, &statement("1.6.0", NAME, BYTES), BYTES);
    let run = Run::new(&secret);
    let offers = [offer(&unreachable), offer(&genuine)];
    let outcome = first_accepted(&offers, |o| run.fetch(o), refused_offer).expect("there are offers");
    assert!(matches!(outcome, Err(DownloadError::Network(_))), "{outcome:?}");
    assert_eq!(genuine.hits(&format!("/{NAME}.b3")), 0, "the next offer was tried");
}
