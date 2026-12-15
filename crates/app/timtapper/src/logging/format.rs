/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/07 14:21:30.341675
+ Revised: 	2026/12/15 18:57:26.464132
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
/// folder ([`home_folders`]) written as `~`.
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

/// This user's home folders as the system names them, each with the forms a log line may use instead: without its
/// drive (`\Users\name`, a path written bare) and, on Windows, its 8.3 short name (`NAME~1`). Longest first, so a
/// folder inside another is hidden whole; a name with no folder in it (`C:\`) is left out.
pub(super) fn home_folders() -> Vec<String> {
    let var = |name: &str| std::env::var(name).ok().filter(|value| !value.trim().is_empty());
    let mut named: Vec<String> = ["USERPROFILE", "HOME"].iter().filter_map(|name| var(name)).collect();
    if let (Some(drive), Some(path)) = (var("HOMEDRIVE"), var("HOMEPATH")) {
        named.push(format!("{drive}{path}"));
    }
    home_variants(&named, short_form)
}

/// The homes in `named` with their variants (see [`home_folders`]): `short` gives a folder's 8.3 name, when it has one.
pub(super) fn home_variants(named: &[String], short: impl Fn(&str) -> Option<String>) -> Vec<String> {
    let mut all = Vec::new();
    for home in named {
        all.push(home.clone());
        all.extend(short(home));
    }
    let mut forms = Vec::new();
    for home in &all {
        forms.push(home.clone());
        forms.extend(without_drive(home));
    }
    forms.retain(|form| names_a_folder(form));
    forms.sort_by_key(|form| std::cmp::Reverse(form.chars().count()));
    let mut unique: Vec<String> = Vec::new();
    for form in forms {
        if !unique.iter().any(|known| same_text(known, &form)) {
            unique.push(form);
        }
    }
    unique
}

/// The home without its drive, as a bare path (`C:\Users\name` gives `\Users\name`); `None` without a drive.
fn without_drive(home: &str) -> Option<String> {
    let mut chars = home.chars();
    let (first, colon) = (chars.next()?, chars.next()?);
    (first.is_ascii_alphabetic() && colon == ':').then(|| chars.as_str().to_owned())
}

/// Whether `form` names a folder below the root: `C:\` and `\` don't, `C:\Users\name` does.
fn names_a_folder(form: &str) -> bool {
    form.split(['\\', '/']).any(|part| !part.is_empty() && !is_drive(part))
}

/// A drive letter and its colon (`C:`).
fn is_drive(part: &str) -> bool {
    without_drive(part).is_some_and(|rest| rest.is_empty())
}

/// Whether two spellings of a path are the same text, letter for letter in any case.
fn same_text(a: &str, b: &str) -> bool {
    a.chars().count() == b.chars().count() && a.chars().zip(b.chars()).all(|(x, y)| same_letter(x, y))
}

/// Case-insensitive for any letter (`É` and `é` alike), as the system's own path comparison is.
fn same_letter(a: char, b: char) -> bool {
    a == b || a.to_lowercase().eq(b.to_lowercase())
}

/// The 8.3 short name of an existing folder, when the volume has one (`GetShortPathNameW`); `None` when it doesn't,
/// or the folder is missing.
#[cfg(windows)]
#[expect(
    unsafe_code,
    reason = "GetShortPathNameW, called twice as its docs ask: once for the size, then into a buffer of that size"
)]
fn short_form(long: &str) -> Option<String> {
    use std::os::windows::ffi::OsStrExt;

    use windows_sys::Win32::Storage::FileSystem::GetShortPathNameW;
    let wide: Vec<u16> = std::ffi::OsStr::new(long)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    // SAFETY: `wide` is NUL-terminated; a zero-size buffer asks for the length only
    let needed = unsafe { GetShortPathNameW(wide.as_ptr(), std::ptr::null_mut(), 0) };
    if needed == 0 {
        return None;
    }
    let mut buffer = vec![0u16; needed as usize];
    // SAFETY: `buffer` has `needed` UTF-16 units, as the call was told
    let written = unsafe { GetShortPathNameW(wide.as_ptr(), buffer.as_mut_ptr(), needed) };
    if written == 0 || written >= needed {
        return None;
    }
    String::from_utf16(&buffer[..written as usize]).ok()
}

/// Other systems have no 8.3 names.
#[cfg(not(windows))]
fn short_form(_: &str) -> Option<String> {
    None
}

/// `text` with every spelling of `home` replaced by `~`: any letter case, and `\` or `/` between its parts (a path
/// is written either way). A match must start and end where a name does (not inside a longer word such as `XC:` or
/// `someonex`). A home written with a leading slash (`/home/name`) takes that slash with it.
pub(super) fn redact_home(text: &str, home: &str) -> String {
    if !names_a_folder(home) {
        return text.to_owned();
    }
    let parts: Vec<&str> = home.split(['\\', '/']).filter(|part| !part.is_empty()).collect();
    let leading = home.starts_with(['\\', '/']);
    let mut out = String::with_capacity(text.len());
    let mut copied = 0;
    for (at, _) in text.char_indices() {
        if at < copied || !starts_name(text, at) {
            continue;
        }
        if let Some(end) = home_at(text, at, &parts) {
            let lead = usize::from(leading && at > copied && text[copied..at].ends_with(['\\', '/']));
            out.push_str(&text[copied..at - lead]);
            out.push('~');
            copied = end;
        }
    }
    out.push_str(&text[copied..]);
    out
}

/// Whether a match may start at `at`: no letter or digit comes before it.
fn starts_name(text: &str, at: usize) -> bool {
    text[..at]
        .chars()
        .next_back()
        .is_none_or(|before| !before.is_alphanumeric())
}

/// Where a match of `parts` (separated by either slash) starts at `start`, the end of it if the home folder is there
/// and ends where a name does.
fn home_at(text: &str, start: usize, parts: &[&str]) -> Option<usize> {
    let mut at = start;
    for (number, part) in parts.iter().enumerate() {
        if number > 0 {
            // one or more slashes: a Debug-formatted path doubles its backslashes
            let slashes = at;
            while let Some(slash) = text[at..].chars().next().filter(|c| matches!(c, '\\' | '/')) {
                at += slash.len_utf8();
            }
            if at == slashes {
                return None;
            }
        }
        at = matched_end(text, at, part)?;
    }
    let ends_name = text[at..].chars().next().is_some_and(char::is_alphanumeric);
    (!ends_name).then_some(at)
}

/// Where `part` ends in `text` at `at`, when `text` has it there (any letter case).
fn matched_end(text: &str, at: usize, part: &str) -> Option<usize> {
    let mut rest = text[at..].chars();
    for want in part.chars() {
        if !same_letter(rest.next()?, want) {
            return None;
        }
    }
    Some(text.len() - rest.as_str().len())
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
    fn a_match_must_start_where_a_name_does() {
        let home = r"C:\Users\someone";
        // the drive's letter is a longer word here: the whole path isn't the home, its bare folder part is
        assert_eq!(redact_home(r"XC:\Users\someone\a", home), r"XC:\Users\someone\a");
        assert_eq!(redact_home(r"XC:\Users\someone\a", r"\Users\someone"), r"XC:~\a");
    }

    #[test]
    fn a_home_in_non_ascii_letters_is_hidden_in_any_case() {
        assert_eq!(redact_home(r"C:\Users\JOSÉ\a", r"C:\Users\josé"), r"~\a");
        assert_eq!(redact_home("at /home/José/x", "/home/José"), "at ~/x");
    }

    #[test]
    fn a_bare_home_path_is_hidden_as_well() {
        let homes = home_variants(&[r"C:\Users\someone".to_owned()], |_| None);
        let line = r"copied from \Users\someone\AppData and C:\Users\someone\x";
        let redacted = homes
            .iter()
            .fold(line.to_owned(), |text, home| redact_home(&text, home));
        assert_eq!(redacted, r"copied from ~\AppData and ~\x");
        assert!(!redacted.to_ascii_lowercase().contains("someone"), "{redacted}");
    }

    #[test]
    fn an_8_3_short_name_is_hidden_as_the_long_one_is() {
        let short = |long: &str| (long == r"C:\Users\someone").then(|| r"C:\Users\SOMEON~1".to_owned());
        let homes = home_variants(&[r"C:\Users\someone".to_owned()], short);
        let line = r"C:\Users\SOMEON~1\AppData, \Users\SOMEON~1\b and C:\Users\someone\c";
        let redacted = homes
            .iter()
            .fold(line.to_owned(), |text, home| redact_home(&text, home));
        assert_eq!(redacted, r"~\AppData, ~\b and ~\c");
    }

    #[test]
    fn a_name_with_no_folder_in_it_is_no_home_to_hide() {
        // HOMEDRIVE=C: with HOMEPATH=\ names the drive's root: hiding it would hide every "C:" in every line
        let homes = home_variants(&[r"C:\".to_owned()], |_| None);
        assert!(homes.is_empty(), "{homes:?}");
        assert_eq!(
            redact_home(r"at C:\Temp and C:\Users", "C:\\"),
            r"at C:\Temp and C:\Users"
        );
    }

    #[cfg(windows)]
    #[test]
    fn the_system_gives_an_existing_folders_short_name_or_none() {
        let folder = std::env::temp_dir();
        let long = folder.display().to_string();
        // a volume with 8.3 names off gives the long name back, which is then no extra form: both are accepted
        if let Some(short) = short_form(&long) {
            assert!(short.len() <= long.len(), "{short} is longer than {long}");
        }
        assert_eq!(short_form(&format!("{long}\\no-such-folder-for-timtapper-test")), None);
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
