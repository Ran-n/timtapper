/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 13:00:41.391504
+ Revised: 	2026/12/16 00:34:31.094360
*/

//! Handing a finished file over (`timtapper_share_sheet::deliver`): the share sheet on Android, a save dialog on
//! Windows, a download on the web. Every screen that hands a file over takes this path, so the notices match.

use timtapper_share_sheet::{Delivery, SharedFile, deliver};

use crate::Reporter;

/// Hands `made` over as `name` of type `mime`, and tells the outcome through `reporter`: "Saved", or why the file
/// couldn't be handed over. A file shared on, or a sheet cancelled, says nothing. `made` is the file's bytes, or the
/// translated sentence that says why they couldn't be made, which is shown as it is.
pub async fn hand_over(reporter: Reporter, name: &str, mime: &str, made: Result<Vec<u8>, String>) {
    let bytes = match made {
        Ok(bytes) => bytes,
        Err(sentence) => return reporter.tell_text(&sentence),
    };
    match deliver(SharedFile {
        name,
        mime,
        bytes: &bytes,
    })
    .await
    {
        Ok(Delivery::Saved) => reporter.info("Saved"),
        Ok(Delivery::Shared | Delivery::Cancelled) => {}
        Err(error) => {
            log_not_handed_over(mime, bytes.len(), &error.reason);
            reporter.tell_text(&reporter.filled(
                "Could not share or save the file ({error})",
                &[("error", &error.reason)],
            ));
        }
    }
}

/// Logs a file that was not handed over by its type and size only: the name comes from the event's name, which the
/// log never holds (`docs/development.md`, Logging).
fn log_not_handed_over(mime: &str, size: usize, reason: &str) {
    tracing::error!(mime, size, reason, "file not handed over");
}

#[cfg(test)]
mod tests {
    use std::{
        io,
        sync::{Arc, Mutex},
    };

    use tracing_subscriber::fmt::MakeWriter;

    use super::log_not_handed_over;

    /// A log writer that keeps what it is given, for the test to read back.
    #[derive(Clone, Default)]
    struct Captured(Arc<Mutex<Vec<u8>>>);

    impl io::Write for Captured {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0
                .lock()
                .map_err(|_| io::Error::other("the log buffer was poisoned"))?
                .extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    impl MakeWriter<'_> for Captured {
        type Writer = Self;

        fn make_writer(&self) -> Self::Writer {
            self.clone()
        }
    }

    #[test]
    fn a_file_not_handed_over_is_logged_by_its_type_and_size_not_its_name() {
        let captured = Captured::default();
        let subscriber = tracing_subscriber::fmt()
            .with_writer(captured.clone())
            .with_ansi(false)
            .finish();
        tracing::subscriber::with_default(subscriber, || {
            log_not_handed_over("image/png", 4096, "the disk is full");
        });
        let log = String::from_utf8_lossy(&captured.0.lock().expect("readable").clone()).into_owned();
        assert!(log.contains("mime=\"image/png\""), "{log}");
        assert!(log.contains("size=4096"), "{log}");
        assert!(log.contains("the disk is full"), "{log}");
        assert!(!log.contains("file="), "the file's name is never logged: {log}");
        assert!(!log.contains("timtapper-"), "the file's name is never logged: {log}");
    }
}
