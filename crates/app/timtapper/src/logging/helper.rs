/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 19:30:00.000000
+ Revised: 	2026/12/15 19:31:01.645366
*/

//! The elevated helper's log (Windows): WARNING and above to its error output, in the app's line format with the home
//! folder written as `~`. The helper runs before the app's logger is set up, and an administrator's console is the
//! one place its lines go, so they are shared the same way the log file's are.

use std::io;

use tracing::{Level, Subscriber};
use tracing_subscriber::fmt::MakeWriter;
use tracing_subscriber::util::SubscriberInitExt;

use super::format::{PythonFormat, home_folders};

/// Makes the helper's log the global logger, writing to standard error.
///
/// # Errors
/// A logger was already set up, so this one can't take over (the message says why).
pub fn install() -> Result<(), String> {
    subscriber(io::stderr, home_folders())
        .try_init()
        .map_err(|err| err.to_string())
}

/// The helper's subscriber: `homes` hidden in each line, and only the lines at WARNING and above written to `writer`.
fn subscriber<W>(writer: W, homes: Vec<String>) -> impl Subscriber + Send + Sync
where
    W: for<'a> MakeWriter<'a> + Send + Sync + 'static,
{
    tracing_subscriber::fmt()
        .with_ansi(false)
        .with_max_level(Level::WARN)
        .with_writer(writer)
        .event_format(PythonFormat { homes })
        .finish()
}

#[cfg(test)]
mod tests {
    use std::io::{self, Write};
    use std::sync::{Arc, Mutex};

    use super::subscriber;

    /// A writer into a shared buffer.
    struct Sink(Arc<Mutex<Vec<u8>>>);

    impl Write for Sink {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0.lock().expect("buffer").extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn the_helper_log_hides_the_home_folder_and_writes_warnings_only() {
        let out = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&out);
        let homes = vec![r"C:\Users\Someone".to_owned()];
        tracing::subscriber::with_default(subscriber(move || Sink(Arc::clone(&sink)), homes), || {
            tracing::info!("routine step");
            tracing::error!("the download at C:\\Users\\Someone\\AppData\\x failed");
        });
        let text = String::from_utf8(out.lock().expect("buffer").clone()).expect("utf-8");
        assert!(
            !text.contains("routine step"),
            "below WARNING nothing is written: {text}"
        );
        assert!(!text.contains("Someone"), "the account name is hidden: {text}");
        assert!(text.contains("[ERROR   ]") && text.contains("failed"), "{text}");
    }
}
