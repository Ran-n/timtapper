/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:00:22.766671
+ Revised: 	2026/12/24 18:20:31.073660
*/

//! `timtapper-leaders official [--dry-run] [--proxy socks5h://host:port] [--direct]`: the daily job that adds the
//! leaders of Bandai's newest sets which the card API lacks (see [`official_update`]). Bandai is asked through the
//! proxy, as every other fetch of this tool. `--direct` (no proxy) runs only on GitHub's runners, where the job
//! runs; a developer's machine never asks Bandai with its own address.

use std::time::Duration;

use timtapper_catalog::official;
use timtapper_catalog_fetch::{Endpoints, HttpSource};

use crate::build::Paths;
use crate::official::IMAGE_URL;
use crate::official_update::{self, Plan};
use crate::proxy;

/// The pause between two of Bandai's pages.
const PAUSE: Duration = Duration::from_secs(2);
/// The variable that GitHub's runners set; `--direct` is refused without it.
const RUNNER_VARIABLE: &str = "GITHUB_ACTIONS";

/// The job's command line, after `official`.
pub const USAGE: &str = "usage: timtapper-leaders official [--dry-run] [--proxy socks5h://host:port] [--direct]\n\n  \
                         --dry-run  show what would change, write nothing\n  --proxy    the SOCKS proxy (default: \
                         $TIMTAPPER_PROXY)\n  --direct   no proxy: GitHub's runners only";

/// Where the job asks: a proxy, or directly on GitHub's runners.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Route {
    /// Through this `socks5h://` proxy.
    Proxy(String),
    /// Directly, from a GitHub runner.
    Direct,
}

impl Route {
    /// The web source that asks `endpoints` by this route: the pages and the pictures both take it, so a proxied run
    /// asks nothing directly.
    ///
    /// # Errors
    /// The web client can't be built.
    fn source(&self, endpoints: Endpoints) -> Result<HttpSource, String> {
        match self {
            Self::Proxy(proxy) => HttpSource::through_proxy(endpoints, proxy),
            Self::Direct => HttpSource::new(endpoints),
        }
        .map_err(|e| e.to_string())
    }

    /// The job's two sources by this route: the pages, and the portraits from the picture address `image`.
    ///
    /// # Errors
    /// The web client can't be built.
    pub fn sources(&self, image: &str) -> Result<(HttpSource, HttpSource), String> {
        let pages = self.source(Endpoints::default())?;
        let pictures = self.source(Endpoints {
            image: image.to_owned(),
            ..Endpoints::default()
        })?;
        Ok((pages, pictures))
    }
}

/// Runs the job with `args` (after `official`).
///
/// # Errors
/// Bad arguments, no route, a page that can't be read, or a file that can't be written.
pub async fn run(args: &[String], proxy_env: Option<String>) -> Result<(), String> {
    let (dry_run, route) = parse(args, proxy_env)?;
    let (source, pictures) = route.sources(IMAGE_URL)?;
    let paths = Paths::workspace();
    let current = official::parse(
        &std::fs::read_to_string(paths.data.join("official_leaders.json")).map_err(|e| e.to_string())?,
    )?;
    let plan = official_update::plan(&source, &source, current, PAUSE).await?;
    report(&plan);
    if dry_run || !plan.changes() {
        return Ok(());
    }
    official_update::apply(&plan, &paths, &pictures).await
}

/// The flags' meaning: `--dry-run`, and the route (`--proxy` or the environment's proxy, or `--direct`).
fn parse(args: &[String], proxy_env: Option<String>) -> Result<(bool, Route), String> {
    let mut dry_run = false;
    let mut direct = false;
    let mut proxy_arg = proxy_env;
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--dry-run" => dry_run = true,
            "--direct" => direct = true,
            "--proxy" => proxy_arg = it.next().cloned(),
            other => return Err(format!("unknown argument {other:?}\n\n{USAGE}")),
        }
    }
    if direct {
        let on_runner = std::env::var(RUNNER_VARIABLE).is_ok_and(|v| v == "true");
        return if on_runner {
            Ok((dry_run, Route::Direct))
        } else {
            Err("--direct runs only on GitHub's runners: this machine asks Bandai through a proxy".into())
        };
    }
    let proxy = proxy::checked(proxy_arg.as_deref())?;
    Ok((dry_run, Route::Proxy(proxy)))
}

/// Says what the plan adds and removes, one line each (card codes and names only).
fn report(plan: &Plan) {
    for leader in &plan.added {
        tracing::info!(code = %leader.code, name = %leader.name, "a leader the card API lacks");
    }
    for code in &plan.removed {
        tracing::info!(code = %code, "the card API lists this leader now: it leaves the official list");
    }
    tracing::info!(
        added = plan.added.len(),
        removed = plan.removed.len(),
        "the official list's plan"
    );
}
