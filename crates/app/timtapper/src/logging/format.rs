/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/07 14:21:30.341675
+ Revised: 	2026/12/07 14:21:30.341675
*/

//! Windows and Android: the Python app's line (see the parent module).

use std::fmt;

use tracing::{Event, Level, Subscriber};
use tracing_subscriber::fmt::format::Writer;
use tracing_subscriber::fmt::{FmtContext, FormatEvent, FormatFields};
use tracing_subscriber::registry::LookupSpan;

/// The Python app's line: `2026-12-02 10:15:00 [INFO    ] timtapper.catalog: message key=value`.
pub(super) struct PythonFormat;

impl<S, N> FormatEvent<S, N> for PythonFormat
where
    S: Subscriber + for<'a> LookupSpan<'a>,
    N: for<'a> FormatFields<'a> + 'static,
{
    fn format_event(&self, ctx: &FmtContext<'_, S, N>, mut writer: Writer<'_>, event: &Event<'_>) -> fmt::Result {
        let meta = event.metadata();
        write!(
            writer,
            "{} [{:<8}] {}: ",
            timtapper_clock::now_local_stamp(),
            level_name(*meta.level()),
            logger_name(meta.target())
        )?;
        ctx.field_format().format_fields(writer.by_ref(), event)?;
        writeln!(writer)
    }
}

/// Python's name for `level`.
fn level_name(level: Level) -> &'static str {
    match level {
        Level::TRACE => "TRACE",
        Level::DEBUG => "DEBUG",
        Level::INFO => "INFO",
        Level::WARN => "WARNING",
        Level::ERROR => "ERROR",
    }
}

/// The logger's name for a target: `timtapper_storage::write_round` reads `timtapper.storage.write_round`, as the
/// Python app's loggers are named; another crate's keeps its name, dotted.
fn logger_name(target: &str) -> String {
    let dotted = target.replace("::", ".");
    match dotted.strip_prefix("timtapper_") {
        Some(rest) => format!("timtapper.{rest}"),
        None => dotted,
    }
}

#[cfg(test)]
mod tests {
    use std::io::{self, Write};
    use std::sync::{Arc, Mutex};

    use tracing_subscriber::layer::SubscriberExt;

    use super::*;

    #[test]
    fn loggers_are_named_as_in_the_python_app() {
        assert_eq!(
            logger_name("timtapper_storage::write_round"),
            "timtapper.storage.write_round"
        );
        assert_eq!(logger_name("timtapper"), "timtapper");
        assert_eq!(logger_name("hyper::client"), "hyper.client");
    }

    #[test]
    fn levels_use_python_names() {
        let names = [Level::TRACE, Level::DEBUG, Level::INFO, Level::WARN, Level::ERROR].map(level_name);
        assert_eq!(names, ["TRACE", "DEBUG", "INFO", "WARNING", "ERROR"]);
    }

    #[test]
    fn a_line_reads_as_the_python_apps() {
        let out = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&out);
        let layer = tracing_subscriber::fmt::layer()
            .event_format(PythonFormat)
            .with_ansi(false)
            .with_writer(move || Sink(Arc::clone(&sink)));
        let subscriber = tracing_subscriber::registry().with(layer);
        tracing::subscriber::with_default(subscriber, || {
            tracing::info!(target: "timtapper_storage::write_round", event_id = 3, "round added");
        });
        let text = String::from_utf8(out.lock().unwrap().clone()).unwrap();
        let (stamp, rest) = text.split_at(19);
        assert!(stamp.chars().all(|c| c.is_ascii_digit() || "-: ".contains(c)), "{text}");
        assert_eq!(
            rest,
            " [INFO    ] timtapper.storage.write_round: round added event_id=3\n"
        );
    }

    /// A writer into a shared buffer.
    struct Sink(Arc<Mutex<Vec<u8>>>);

    impl Write for Sink {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
}
