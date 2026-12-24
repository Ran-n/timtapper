/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:23.457931
+ Revised: 	2026/12/24 19:27:32.247733
*/

//! `timtapper-leaders [--force] [--proxy socks5h://host:port]`: builds the bundled leader catalogue and portraits.
//! `timtapper-leaders official …`: the daily job that adds the newest sets' leaders the card API lacks ([`official_job`]).
//! The proxy comes from `--proxy` or `TIMTAPPER_PROXY`; without one it refuses to run.

use std::process::ExitCode;

use timtapper_catalog_fetch::{Endpoints, HttpSource};
use timtapper_leaders::{
    build::{self, Force, Paths, Sources},
    official, official_job,
    proxy::{self, PROXY_ENV},
};

const USAGE: &str = "usage: timtapper-leaders [--force] [--proxy socks5h://host:port]\n\n  --force   re-crop every \
                     portrait, not only missing ones\n  --proxy   the SOCKS proxy to fetch through (default: \
                     $TIMTAPPER_PROXY)";

/// The level `LOG_LEVEL` names, as the app reads it: `warn` or `warning`, any case; `None` for any other text.
fn level_named(text: &str) -> Option<tracing::Level> {
    let name = text.trim().to_ascii_lowercase();
    let known = if name == "warning" { "warn" } else { name.as_str() };
    known.parse().ok()
}

/// Logs to the terminal at `LOG_LEVEL`, INFO when unset or misspelt.
fn start_logging() {
    let wanted = std::env::var("LOG_LEVEL").unwrap_or_default();
    let level = level_named(&wanted);
    tracing_subscriber::fmt()
        .with_target(true)
        .with_max_level(level.unwrap_or(tracing::Level::INFO))
        .init();
    if level.is_none() && !wanted.trim().is_empty() {
        tracing::warn!("LOG_LEVEL={wanted:?} names no level: logging at INFO");
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    start_logging();
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("official") {
        return match official_job::run(&args[1..], std::env::var(PROXY_ENV).ok()).await {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                tracing::error!("{e}");
                ExitCode::FAILURE
            }
        };
    }
    let mut force = Force::No;
    let mut proxy_arg = std::env::var(PROXY_ENV).ok();
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--force" => force = Force::Yes,
            "--proxy" => proxy_arg = it.next().cloned(),
            "-h" | "--help" => {
                println!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            other => {
                eprintln!("unknown argument {other:?}\n\n{USAGE}");
                return ExitCode::from(2);
            }
        }
    }
    match run(proxy_arg.as_deref(), force).await {
        Ok(report) if report.failed.is_empty() => ExitCode::SUCCESS,
        Ok(report) => {
            tracing::error!(failed = %report.failed.join(", "), "some portraits failed");
            ExitCode::FAILURE
        }
        Err(e) => {
            tracing::error!("{e}");
            ExitCode::FAILURE
        }
    }
}

async fn run(proxy_arg: Option<&str>, force: Force) -> Result<build::Report, String> {
    let proxy = proxy::checked(proxy_arg)?;
    let api = HttpSource::through_proxy(Endpoints::default(), &proxy).map_err(|e| e.to_string())?;
    let pictures = Endpoints {
        image: official::IMAGE_URL.to_owned(),
        ..Endpoints::default()
    };
    let official = HttpSource::through_proxy(pictures, &proxy).map_err(|e| e.to_string())?;
    let sources = Sources {
        api: &api,
        official: &official,
    };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| e.to_string())?;
    let now = i64::try_from(now.as_secs()).map_err(|e| e.to_string())?;
    let report = build::run(sources, &Paths::workspace(), force, now).await?;
    tracing::info!(
        leaders = report.leaders,
        written = report.written,
        failed = report.failed.len(),
        "done"
    );
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::level_named;
    use tracing::Level;

    #[test]
    fn the_level_is_read_as_the_app_reads_it() {
        assert_eq!(level_named("warning"), Some(Level::WARN));
        assert_eq!(level_named(" WARN "), Some(Level::WARN));
        assert_eq!(level_named("Debug"), Some(Level::DEBUG));
        assert_eq!(level_named("verbose"), None);
        assert_eq!(level_named(""), None);
    }
}
