/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 21:51:23.999563
+ Revised: 	2026/12/22 19:31:18.349460
*/

//! Deleting a download once it is placed, and keeping one handed to Android's installer.

use super::*;
use crate::updates::fetch::{goes_into_place, settle};
use crate::updates::place::discard;
use timtapper_updater::download::DownloadError;
use timtapper_updater::install;

fn download(dir: &std::path::Path) -> PathBuf {
    let file = dir.join("timtapper-update-1.apk");
    std::fs::write(&file, b"apk").expect("download");
    file
}

#[test]
fn a_download_handed_to_android_stays_for_its_installer_to_read() {
    let dir = tempfile::tempdir().expect("dir");
    let file = download(dir.path());
    discard(&file, &Ok(Installed::HandedOver));
    assert!(file.is_file());
}

#[test]
fn a_placed_or_refused_download_is_deleted() {
    let dir = tempfile::tempdir().expect("dir");
    let file = download(dir.path());
    discard(&file, &Ok(Installed::Replaced(dir.path().join("timtapper.exe"))));
    assert!(!file.exists());
    let file = download(dir.path());
    discard(
        &file,
        &Err(UpdateError::Checksum {
            version: "1.6.0".into(),
        }),
    );
    assert!(!file.exists());
}

#[test]
fn a_download_an_elevated_helper_may_still_read_stays() {
    let dir = tempfile::tempdir().expect("dir");
    let file = download(dir.path());
    let too_slow = UpdateError::Replace {
        path: "timtapper.exe".into(),
        reason: install::HELPER_TOO_SLOW.into(),
        page: "https://example.invalid".into(),
    };
    discard(&file, &Err(too_slow));
    assert!(file.is_file());
}

#[test]
fn a_failed_elevated_update_still_deletes_its_download() {
    let dir = tempfile::tempdir().expect("dir");
    let file = download(dir.path());
    let failed = UpdateError::Replace {
        path: "timtapper.exe".into(),
        reason: "the update failed with administrator rights".into(),
        page: "https://example.invalid".into(),
    };
    discard(&file, &Err(failed));
    assert!(!file.exists());
}

#[test]
fn a_download_already_gone_is_no_error() {
    let dir = tempfile::tempdir().expect("dir");
    discard(
        &dir.path().join("gone.apk"),
        &Ok(Installed::Replaced(dir.path().join("timtapper.exe"))),
    );
}

/// A log sink the test can read back: the subscriber writes into it.
#[derive(Clone, Default)]
struct Captured(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);

impl std::io::Write for Captured {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for Captured {
    type Writer = Captured;

    fn make_writer(&'a self) -> Captured {
        self.clone()
    }
}

#[test]
fn a_panicking_job_is_logged_with_its_message_and_its_thread() {
    let sink = Captured::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(sink.clone())
        .with_ansi(false)
        .finish();
    let got: Option<u8> = tracing::subscriber::with_default(subscriber, || {
        run_logged("timtapper-update", || panic!("the job broke"))
    });
    assert_eq!(got, None, "no value from a panicked job");
    let text = String::from_utf8_lossy(&sink.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner)).into_owned();
    assert!(text.contains("the job broke"), "the message is logged: {text}");
    assert!(text.contains("timtapper-update"), "the thread is named: {text}");
    assert!(
        text.contains("timtapper::update"),
        "the target is the updater's: {text}"
    );
}

#[test]
fn a_job_that_finishes_gives_its_value_and_logs_nothing() {
    let sink = Captured::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(sink.clone())
        .with_ansi(false)
        .finish();
    let got = tracing::subscriber::with_default(subscriber, || run_logged("timtapper-update", || 7u8));
    assert_eq!(got, Some(7));
    assert!(
        sink.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .is_empty()
    );
}

#[test]
fn a_cancel_as_the_download_finishes_stops_the_install() {
    // regression: the flag was read only while downloading, so a late Cancel was taken and the update installed anyway
    let (progress, mut steps) = futures_channel::mpsc::unbounded::<Step>();
    assert!(!goes_into_place(&AtomicBool::new(true), &progress));
    assert!(steps.try_recv().is_err(), "nothing is said to be installing");
    assert!(goes_into_place(&AtomicBool::new(false), &progress));
    assert_eq!(steps.try_recv().ok(), Some(Step::Installing));
}

#[test]
fn a_cancelled_download_is_no_error() {
    assert!(matches!(
        settle(Err(DownloadError::Cancelled), "2.3.2", "page"),
        Ok(None)
    ));
}

#[test]
fn a_refused_checksum_is_still_an_error() {
    assert!(matches!(
        settle(Err(DownloadError::Mismatch), "2.3.2", "page"),
        Err(UpdateError::Checksum { version }) if version == "2.3.2"
    ));
}
