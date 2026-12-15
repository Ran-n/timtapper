/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/07 01:00:00.052310
+ Revised: 	2026/12/15 16:34:37.819755
*/

//! Windows and Android: the filter and the log file (see the parent module).

use std::io::{self, Write};
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};

use tracing::Level;
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::filter::Targets;
use tracing_subscriber::fmt::MakeWriter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

use super::format::PythonFormat;

mod reentry;
use reentry::InFile;

/// Log files kept: a week of days.
const DAYS_KEPT: usize = 7;
/// Lines kept in memory before the file opens, at most (a start logs a few hundred bytes).
const WAITING_CAP: usize = 1 << 20;

/// The log file's state: lines waiting for it, the day's file, or none (it couldn't be opened).
enum FileState {
    Waiting(Vec<u8>),
    Open(RollingFileAppender),
    Off,
}

/// Where file lines go.
static FILE: Mutex<FileState> = Mutex::new(FileState::Waiting(Vec::new()));

fn file() -> MutexGuard<'static, FileState> {
    // a panic mid-line leaves at worst half a line: keep logging
    FILE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Installs the logger: timtapper's crates at `level`, every other at WARNING and above, to standard output and the
/// log file.
pub(super) fn install(level: Level) {
    let filter = Targets::new().with_default(Level::WARN).with_target("timtapper", level);
    let console = tracing_subscriber::fmt::layer()
        .event_format(PythonFormat::new())
        .with_ansi(false)
        .with_writer(io::stdout);
    let file = tracing_subscriber::fmt::layer()
        .event_format(PythonFormat::new())
        .with_ansi(false)
        .with_writer(FileLines);
    if let Err(err) = tracing_subscriber::registry()
        .with(console)
        .with(file)
        .with(filter)
        .try_init()
    {
        tracing::warn!(%err, "the logger was set up already");
    }
}

/// Opens the day's log file in `data_dir/logs` and writes the lines that waited for it. On failure the lines go to
/// standard output only, and the reason is logged.
pub fn open_file(data_dir: &Path) {
    let folder = data_dir.join("logs");
    // made first: the appender prunes old files before it makes the folder, and prints an error when there is none
    let opened = std::fs::create_dir_all(&folder)
        .map_err(|e| e.to_string())
        .and_then(|()| {
            RollingFileAppender::builder()
                .rotation(Rotation::DAILY)
                .filename_prefix("timtapper")
                .filename_suffix("log")
                .max_log_files(DAYS_KEPT)
                .build(&folder)
                .map_err(|e| e.to_string())
        });
    let failure = {
        // the lock is held while the file is written, so a panic there must not lock it again (see InFile)
        let _in_file = InFile::enter();
        let mut state = file();
        let waiting = match std::mem::replace(&mut *state, FileState::Off) {
            FileState::Waiting(lines) => lines,
            FileState::Open(appender) => {
                *state = FileState::Open(appender);
                return;
            }
            FileState::Off => Vec::new(),
        };
        match opened {
            Ok(mut appender) => match appender.write_all(&waiting) {
                Ok(()) => {
                    *state = FileState::Open(appender);
                    None
                }
                Err(err) => Some(err.to_string()),
            },
            Err(err) => Some(err),
        }
    };
    match failure {
        None => tracing::info!(folder = %folder.display(), "log file open"),
        Some(err) => tracing::warn!(folder = %folder.display(), %err, "no log file: logging to the console only"),
    }
}

/// Gives up the log file (there is no data folder): the lines waiting for it are dropped, and the next go to standard
/// output only.
pub fn no_file() {
    *file() = FileState::Off;
}

/// The writer the file layer gets for each line.
struct FileLines;

impl<'a> MakeWriter<'a> for FileLines {
    type Writer = FileLines;

    fn make_writer(&'a self) -> Self::Writer {
        FileLines
    }
}

impl Write for FileLines {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let Some(_in_file) = InFile::enter() else {
            // a line logged while this thread writes the file (a panic in the write ran the hook): it goes to standard
            // error, since the file's lock is this thread's own
            io::stderr().write_all(bytes)?;
            return Ok(bytes.len());
        };
        match &mut *file() {
            FileState::Waiting(lines) => {
                if lines.len() + bytes.len() <= WAITING_CAP {
                    lines.extend_from_slice(bytes);
                }
                Ok(bytes.len())
            }
            FileState::Open(appender) => appender.write(bytes),
            FileState::Off => Ok(bytes.len()),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        let Some(_in_file) = InFile::enter() else {
            return io::stderr().flush();
        };
        match &mut *file() {
            FileState::Open(appender) => appender.flush(),
            FileState::Waiting(_) | FileState::Off => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn early_lines_wait_for_the_file_and_go_first() {
        let data = tempfile::tempdir().unwrap();
        FileLines.write_all(b"before\n").unwrap();
        open_file(data.path());
        open_file(data.path()); // a second call keeps the open file
        FileLines.write_all(b"after\n").unwrap();
        FileLines.flush().unwrap();
        no_file(); // closes the file so the folder can go
        let logs: Vec<_> = std::fs::read_dir(data.path().join("logs"))
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect();
        assert_eq!(logs.len(), 1, "{logs:?}");
        let name = logs[0].file_stem().unwrap().to_string_lossy().into_owned();
        assert!(name.starts_with("timtapper."), "{name}");
        assert_eq!(logs[0].extension().unwrap(), "log");
        assert_eq!(std::fs::read_to_string(&logs[0]).unwrap(), "before\nafter\n");

        // a folder that can't be made leaves the file off, and lines go nowhere but the console
        let blocked = data.path().join("blocked");
        std::fs::write(&blocked, b"").unwrap();
        open_file(&blocked);
        assert!(matches!(*file(), FileState::Off));
        FileLines.write_all(b"dropped\n").unwrap();
    }

    #[test]
    fn a_line_logged_while_the_file_is_locked_on_this_thread_does_not_deadlock() {
        // what a panic inside the file's write does: the hook logs on the thread that holds the lock
        let (done, finished) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _lock = file();
            let _in_file = InFile::enter().expect("entered");
            let written = FileLines.write(b"reentered\n").is_ok();
            done.send(written).expect("reported");
        });
        let written = finished
            .recv_timeout(std::time::Duration::from_secs(10))
            .expect("the re-entered line returned instead of locking the file again");
        assert!(written);
    }
}
