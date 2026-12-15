/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/07 14:21:30.341675
+ Revised: 	2026/12/15 11:36:56.441005
*/

//! Windows and Android: the Python app's line (see the parent module). A line from a bug report's log file is shared,
//! so the user's home folder (the account name in it) is written as `~` in every line, whatever the case and slash
//! direction the path was written in.

use std::fmt;

use tracing::{Event, Level, Subscriber};
use tracing_subscriber::fmt::format::Writer;
use tracing_subscriber::fmt::{FmtContext, FormatEvent, FormatFields};
use tracing_subscriber::registry::LookupSpan;

/// The Python app's line: `2026-12-02 10:15:00 [INFO    ] timtapper.catalog: message key=value`, with the home
/// folder ([`home_folder`]) written as `~`.
pub(super) struct PythonFormat {
    /// The home folders to hide, longest first ([`home_folders`]).
    pub(super) homes: Vec<String>,
}

impl PythonFormat {
    /// The format for this user's home folders.
    pub(super) fn new() -> Self {
        Self { homes: home_folders() }
    }
}

impl<S, N> FormatEvent<S, N> for PythonFormat
where
    S: Subscriber + for<'a> LookupSpan<'a>,
    N: for<'a> FormatFields<'a> + 'static,
{
    fn format_event(&self, ctx: &FmtContext<'_, S, N>, mut writer: Writer<'_>, event: &Event<'_>) -> fmt::Result {
        let meta = event.metadata();
        let mut line = format!(
            "{} [{:<8}] {}: ",
            timtapper_clock::now_local_stamp(),
            level_name(*meta.level()),
            logger_name(meta.target())
        );
        ctx.field_format().format_fields(Writer::new(&mut line), event)?;
        let redacted = self.homes.iter().fold(line, |text, home| redact_home(&text, home));
        write!(writer, "{redacted}")?;
        writeln!(writer)
    }
}

/// This user's home folders as the system names them: `USERPROFILE` and `HOME`, or `HOMEDRIVE` with `HOMEPATH`
/// (each only when set), without repeats, the longest first so a folder inside another is hidden whole.
pub(super) fn home_folders() -> Vec<String> {
    let var = |name: &str| std::env::var(name).ok().filter(|value| !value.trim().is_empty());
    let mut named: Vec<String> = ["USERPROFILE", "HOME"].iter().filter_map(|name| var(name)).collect();
    if let (Some(drive), Some(path)) = (var("HOMEDRIVE"), var("HOMEPATH")) {
        named.push(format!("{drive}{path}"));
    }
    named.sort_by_key(|home| std::cmp::Reverse(home.len()));
    let mut unique: Vec<String> = Vec::new();
    for home in named {
        if !unique.iter().any(|known| known.eq_ignore_ascii_case(&home)) {
            unique.push(home);
        }
    }
    unique
}

/// `text` with every spelling of `home` replaced by `~`: any letter case, and `\` or `/` between its parts (a path
/// is written either way). A match must end where the path does (not in the middle of a longer name). A home written
/// with a leading slash (`/home/name`) takes that slash with it.
pub(super) fn redact_home(text: &str, home: &str) -> String {
    let parts: Vec<&[u8]> = home
        .split(['\\', '/'])
        .filter(|part| !part.is_empty())
        .map(str::as_bytes)
        .collect();
    if parts.is_empty() {
        return text.to_owned();
    }
    let leading = home.starts_with(['\\', '/']);
    let bytes = text.as_bytes();
    let (mut out, mut copied, mut at) = (String::with_capacity(text.len()), 0, 0);
    while at < bytes.len() {
        match home_at(bytes, at, &parts) {
            Some(end) => {
                let lead = usize::from(leading && at > copied && matches!(bytes[at - 1], b'\\' | b'/'));
                out.push_str(&text[copied..at - lead]);
                out.push('~');
                (copied, at) = (end, end);
            }
            None => at += 1,
        }
    }
    out.push_str(&text[copied..]);
    out
}

/// Where a match of `parts` (separated by either slash) starts at `start`, the end of it if the home folder is there.
fn home_at(bytes: &[u8], start: usize, parts: &[&[u8]]) -> Option<usize> {
    let mut at = start;
    for (number, part) in parts.iter().enumerate() {
        if number > 0 {
            // one or more slashes: a Debug-formatted path doubles its backslashes
            let slashes = at;
            while matches!(bytes.get(at), Some(b'\\' | b'/')) {
                at += 1;
            }
            if at == slashes {
                return None;
            }
        }
        let end = at + part.len();
        if !bytes.get(at..end)?.eq_ignore_ascii_case(part) {
            return None;
        }
        at = end;
    }
    // a longer name (`someonex`, `someoneé`) is not this folder
    match bytes.get(at) {
        Some(byte) if byte.is_ascii_alphanumeric() || *byte >= 0x80 => None,
        _ => Some(at),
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
    fn the_home_folder_is_written_as_tilde_in_either_slash_and_any_case() {
        let home = r"C:\Users\Someone";
        let line = r"db at C:\Users\Someone\AppData\x.db and c:/users/someone/y and C:\USERS/SOMEONE";
        assert_eq!(redact_home(line, home), r"db at ~\AppData\x.db and ~/y and ~");
        assert_eq!(redact_home("C:/Users/someone", "C:\\Users\\someone"), "~");
    }

    #[test]
    fn a_longer_or_other_name_and_text_without_it_are_left_alone() {
        let home = r"C:\Users\someone";
        assert_eq!(redact_home(r"C:\Users\someonex\a", home), r"C:\Users\someonex\a");
        assert_eq!(redact_home(r"C:\Users\someoneé", home), r"C:\Users\someoneé");
        assert_eq!(redact_home("no path here", home), "no path here");
        assert_eq!(redact_home("café C:\\Users\\someone", home), "café ~");
    }

    #[test]
    fn a_home_with_non_ascii_letters_is_hidden_too() {
        assert_eq!(redact_home("at /home/José/x", "/home/José"), "at ~/x");
        assert_eq!(redact_home("/home/José", "/home/José"), "~");
    }

    #[test]
    fn a_folder_inside_another_is_hidden_whole_when_listed_first() {
        let homes = [r"C:\Users\someone\Documents".to_owned(), r"C:\Users\someone".to_owned()];
        let line = r"a C:\Users\someone\Documents\x and C:\Users\someone\y";
        let redacted = homes
            .iter()
            .fold(line.to_owned(), |text, home| redact_home(&text, home));
        assert_eq!(redacted, r"a ~\x and ~\y");
    }

    #[test]
    fn a_line_has_no_home_folder_in_any_field() {
        let out = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&out);
        let format = PythonFormat {
            homes: vec![r"C:\Users\someone".into()],
        };
        let layer = tracing_subscriber::fmt::layer()
            .event_format(format)
            .with_ansi(false)
            .with_writer(move || Sink(Arc::clone(&sink)));
        let subscriber = tracing_subscriber::registry().with(layer);
        tracing::subscriber::with_default(subscriber, || {
            tracing::info!(target: "timtapper::update", path = r"C:\Users\someone\AppData\db", "stored");
        });
        let text = String::from_utf8(out.lock().unwrap().clone()).unwrap();
        assert!(text.contains(r#"path="~\\AppData\\db""#), "{text}");
        assert!(!text.to_ascii_lowercase().contains("someone"), "{text}");
    }

    #[test]
    fn a_line_reads_as_the_python_apps() {
        let out = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&out);
        let layer = tracing_subscriber::fmt::layer()
            .event_format(PythonFormat { homes: Vec::new() })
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
