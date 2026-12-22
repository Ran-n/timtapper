/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:04:27.866439
+ Revised: 	2026/12/22 19:45:40.397876
*/

//! The Bandai TCG+ sign-in check (TODO 46, step 6), for the driven build only: with `tcg_plus_check.txt` in the data
//! folder, the app runs one sign-in window on the site the file names, then the secret store's round trip, and
//! writes `tcg_plus_check.out`. The file names the site as `url=…`, `host=…` and `timeout=<seconds>` lines. The
//! token never reaches the output: only its length. Both steps are on a thread of their own, so the app's UI keeps
//! running while the window is open.

use std::path::{Path, PathBuf};
use std::time::Duration;

use timtapper_tcg_plus_session::{SignInRequest, Site, Token, TokenVault, sign_in_with};

const TRIGGER: &str = "tcg_plus_check.txt";
const OUTPUT: &str = "tcg_plus_check.out";
const VAULT_NAME: &str = "driver_check";
const SECRET: &str = "driver-check-secret";

/// Runs the check if its trigger file is there; the trigger is removed first, so a check runs once.
pub fn run_if_asked() {
    let Ok(folder) = timtapper_paths::data_dir().map(|dir| dir.path().clone()) else {
        tracing::error!("driver: no data folder for the TCG+ check");
        return;
    };
    let trigger = folder.join(TRIGGER);
    if !trigger.exists() {
        return;
    }
    let asked = std::fs::read_to_string(&trigger);
    if let Err(error) = std::fs::remove_file(&trigger) {
        tracing::error!(%error, "driver: the TCG+ check's trigger wasn't removed");
    }
    std::thread::spawn(move || match asked {
        Ok(text) => write_report(&folder, &check(&text)),
        Err(error) => write_report(&folder, &format!("sign_in=error: {error}\n")),
    });
}

/// The report of one check: the sign-in's outcome and the vault's, without the token.
fn check(text: &str) -> String {
    let request = parse_request(text);
    let sign_in = match request {
        Ok(request) => match sign_in_with(&request) {
            Ok(session) => format!("sign_in=token token_len={}", session.token.as_str().len()),
            Err(error) => format!("sign_in=error: {error}"),
        },
        Err(why) => format!("sign_in=error: {why}"),
    };
    format!("{sign_in}\nvault={}\n", vault_check())
}

fn parse_request(text: &str) -> Result<SignInRequest, String> {
    let (mut url, mut host, mut seconds) = (None, None, 120_u64);
    for line in text.lines() {
        match line.split_once('=') {
            Some(("url", value)) => url = Some(value.trim().to_owned()),
            Some(("host", value)) => host = Some(value.trim().to_owned()),
            Some(("timeout", value)) => seconds = value.trim().parse().map_err(|e| format!("timeout: {e}"))?,
            _ => {}
        }
    }
    Ok(SignInRequest {
        title: "TCG+ sign-in (test)".to_owned(),
        help: "Sign in with your Bandai Namco ID. This window closes by itself.".to_owned(),
        site: Site {
            url: url.ok_or("no url= line")?,
            host: host.ok_or("no host= line")?,
        },
        profile: PathBuf::new(),
        program: PathBuf::new(),
        hidden: false,
        timeout: Duration::from_secs(seconds),
        remembered_email: None,
    })
}

/// The secret store's round trip: save, read back, forget, and nothing left. `ok` or the step that failed.
fn vault_check() -> String {
    let vault = TokenVault::named(VAULT_NAME);
    let steps = (|| -> Result<bool, String> {
        vault.save(SECRET).map_err(|e| format!("save: {e}"))?;
        let read = vault.load().map_err(|e| format!("load: {e}"))?;
        vault.forget().map_err(|e| format!("forget: {e}"))?;
        let left = vault.load().map_err(|e| format!("load after forget: {e}"))?;
        Ok(read.as_ref().map(Token::as_str) == Some(SECRET) && left.is_none())
    })();
    match steps {
        Ok(true) => "ok".to_owned(),
        Ok(false) => "error: the secret didn't round trip".to_owned(),
        Err(why) => format!("error: {why}"),
    }
}

fn write_report(folder: &Path, report: &str) {
    if let Err(error) = std::fs::write(folder.join(OUTPUT), report) {
        tracing::error!(%error, "driver: the TCG+ check's report wasn't written");
    }
    tracing::info!("driver: TCG+ check finished");
}
