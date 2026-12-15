/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 02:36:50.328151
+ Revised: 	2026/12/15 19:31:01.529899
*/

//! What the command line asks before any window or log: `--version`, and on Windows the updater's elevated helper
//! (`--replace-installed`, run with administrator rights to update an all-users install).

/// What `main` does next.
#[derive(Debug, PartialEq, Eq)]
pub enum Next {
    /// Open the app.
    Window,
    /// Exit at once with this code.
    Exit(i32),
}

/// Answers the command line in `args` (without the program name).
pub fn answer(args: &[String]) -> Next {
    match args.first().map(String::as_str) {
        Some("--version") => {
            println!("Timtapper {}", timtapper_updater::target::VERSION);
            Next::Exit(0)
        }
        #[cfg(windows)]
        Some(timtapper_updater::install::HELPER_ARG) => {
            helper_log();
            Next::Exit(timtapper_updater::install::run_helper(&args[1..]))
        }
        _ => Next::Window,
    }
}

/// The elevated helper's log: its error output, at WARNING and above. It runs before the app's log is set up, and when
/// it runs elevated its output has no console; the report beside the download is what the app reads. A run by hand
/// shows the same lines on its console. If the log can't be set up, that is said on standard error and the helper runs on.
#[cfg(windows)]
fn helper_log() {
    if let Err(why) = crate::logging::helper::install() {
        eprintln!(
            "timtapper: the helper's log is off ({why}); its failures still go to the report beside the download"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::{Next, answer};

    #[test]
    fn version_exits_and_anything_else_opens_the_app() {
        assert_eq!(answer(&["--version".into()]), Next::Exit(0));
        assert_eq!(answer(&[]), Next::Window);
        assert_eq!(answer(&["--minimized".into()]), Next::Window);
    }

    #[cfg(windows)]
    #[test]
    fn the_helper_with_wrong_arguments_fails_without_touching_anything() {
        assert_eq!(
            answer(&["--replace-installed".into(), "only-one".into()]),
            Next::Exit(1)
        );
    }
}
