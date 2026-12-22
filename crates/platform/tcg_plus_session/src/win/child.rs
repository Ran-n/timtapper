/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:57:59.359342
+ Revised: 	2026/12/22 20:48:39.034629
*/

//! The sign-in window, run in the app's own child process (Windows): WebView2 through wry, in a tao window. It opens
//! TCG+'s message page on its own profile and polls it once a second: the session token on TCG+'s host, the login
//! button's address (followed once, to the login page), and the e-mail typed on the login page (remembered for the
//! next sign-in when asked). A navigation to a host that refuses embedded browsers ends the sign-in. It answers
//! once, on stdout, and its log lines go to stderr. Nothing it logs holds a token, an address with a query or an
//! e-mail.

use std::io::{self, BufRead, Write};
use std::time::{Duration, Instant};

use tao::dpi::LogicalSize;
use tao::event::{Event, StartCause, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoop, EventLoopBuilder, EventLoopProxy};
use tao::window::{Window, WindowBuilder};
use wry::{WebContext, WebView, WebViewBuilder};

use crate::TARGET;
use crate::answer::Answer;
use crate::host::{is_refused_host, url_host};
use crate::page::{Observed, fill_email_script, observe_script};
use crate::request::Config;
use crate::token::Session;

const POLL: Duration = Duration::from_secs(1);
const WINDOW_SIZE: (f64, f64) = (980.0, 800.0);

/// What the window's loop is told from outside its thread.
#[derive(Debug)]
enum UserEvent {
    /// The page's observation, as the engine's JSON.
    Observed(String),
    /// The window navigated to a host that refuses embedded browsers.
    EmbeddedRefused,
}

/// What the loop remembers between its events: whether the login button was followed, and the last e-mail seen.
#[derive(Debug, Default)]
struct Progress {
    followed_login: bool,
    last_email: Option<String>,
}

/// The window's whole run; returns the exit code once it has answered (the event loop then exits the process).
pub(crate) fn run() -> i32 {
    tracing_subscriber::fmt()
        .with_writer(io::stderr)
        .with_ansi(false)
        .with_max_level(tracing::Level::INFO)
        .init();
    let config = match read_config() {
        Ok(config) => config,
        Err(why) => return answer(&Answer::Failed(why)),
    };
    if let Err(why) = wry::webview_version() {
        tracing::error!(target: TARGET, %why, "no WebView2 runtime found");
        return answer(&Answer::EngineMissing);
    }
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    open(event_loop, config)
}

/// Reads the configuration: the first line of stdin, one JSON object.
fn read_config() -> Result<Config, String> {
    let mut line = String::new();
    io::stdin()
        .lock()
        .read_line(&mut line)
        .map_err(|error| format!("no configuration: {error}"))?;
    serde_json::from_str(&line).map_err(|error| format!("unreadable configuration ({:?})", error.classify()))
}

/// Opens the window and its web view, then runs the loop until an answer ends the process.
fn open(event_loop: EventLoop<UserEvent>, config: Config) -> i32 {
    let window = WindowBuilder::new()
        .with_title(format!("{} · {}", config.title, config.help))
        .with_inner_size(LogicalSize::new(WINDOW_SIZE.0, WINDOW_SIZE.1))
        .with_visible(!config.hidden)
        .build(&event_loop);
    let window = match window {
        Ok(window) => window,
        Err(error) => return answer(&Answer::Failed(format!("the window didn't open: {error}"))),
    };
    let mut context = WebContext::new(Some(config.profile.clone()));
    let proxy = event_loop.create_proxy();
    let webview = match build_webview(&window, &mut context, &config.url, &proxy) {
        Ok(webview) => webview,
        Err(error) => return answer(&Answer::Failed(format!("the web view didn't open: {error}"))),
    };
    let mut progress = Progress::default();
    event_loop.run(move |event, _target, flow| {
        // the loop owns the window and the web view: they live until the process ends
        let _keep = (&window, &context);
        *flow = ControlFlow::WaitUntil(Instant::now() + POLL);
        match event {
            Event::NewEvents(StartCause::Init | StartCause::ResumeTimeReached { .. }) => {
                poll(&webview, &config, &proxy);
            }
            Event::UserEvent(UserEvent::Observed(json)) => {
                on_observed(&webview, &mut progress, &json);
            }
            Event::UserEvent(UserEvent::EmbeddedRefused) => {
                std::process::exit(answer(&Answer::EmbeddedRefused));
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                std::process::exit(answer(&Answer::Cancelled));
            }
            _ => {}
        }
    })
}

/// Builds the web view on `url`: its page loads are logged, and a navigation to a refusing host is stopped and
/// reported to the loop.
fn build_webview(
    window: &Window,
    context: &mut WebContext,
    url: &str,
    proxy: &EventLoopProxy<UserEvent>,
) -> wry::Result<WebView> {
    let refused = proxy.clone();
    WebViewBuilder::new_with_web_context(context)
        .with_url(url)
        .with_navigation_handler(move |next| navigation_allowed(&next, &refused))
        .with_on_page_load_handler(|event, page| {
            let phase = if matches!(event, wry::PageLoadEvent::Finished) {
                "finished"
            } else {
                "started"
            };
            tracing::info!(target: TARGET, phase, page = %without_query(&page), "page load");
        })
        .build(window)
}

/// Whether the window may go to `url`: not to a host that refuses embedded browsers, which is reported to the loop.
fn navigation_allowed(url: &str, proxy: &EventLoopProxy<UserEvent>) -> bool {
    let host = url_host(url).unwrap_or_default();
    if !is_refused_host(&host) {
        return true;
    }
    tracing::info!(target: TARGET, host = %host, "navigation to a host that refuses embedded browsers");
    if proxy.send_event(UserEvent::EmbeddedRefused).is_err() {
        tracing::debug!(target: TARGET, "the window closed before the refusal was reported");
    }
    false
}

/// Asks the page what it shows, and fills the remembered e-mail into the login page when there is one.
fn poll(webview: &WebView, config: &Config, proxy: &EventLoopProxy<UserEvent>) {
    let proxy = proxy.clone();
    let asked = webview.evaluate_script_with_callback(&observe_script(&config.host), move |json| {
        if proxy.send_event(UserEvent::Observed(json)).is_err() {
            tracing::debug!(target: TARGET, "the window closed before the page was read");
        }
    });
    if let Err(error) = asked {
        tracing::warn!(target: TARGET, %error, "the page could not be read");
    }
    if let Some(email) = &config.remembered_email
        && let Err(error) = webview.evaluate_script(&fill_email_script(&config.host, email))
    {
        tracing::warn!(target: TARGET, %error, "the remembered e-mail could not be filled");
    }
}

/// Acts on the page's observation: the token ends the window; the login button is followed once; an e-mail seen is
/// kept for the answer.
fn on_observed(webview: &WebView, progress: &mut Progress, json: &str) {
    let Some(seen) = Observed::parse(json) else {
        tracing::debug!(target: TARGET, "the page's observation was not read");
        return;
    };
    if let Some(email) = seen.email.clone() {
        progress.last_email = Some(email);
    }
    if let Some(token) = seen.token() {
        let session = Session {
            token,
            email: progress.last_email.clone(),
        };
        std::process::exit(answer(&Answer::Token(session)));
    }
    if let (Some(login), false) = (seen.login, progress.followed_login) {
        progress.followed_login = true;
        tracing::info!(target: TARGET, host = %url_host(&login).unwrap_or_default(), "opening the login page");
        if let Err(error) = webview.load_url(&login) {
            tracing::warn!(target: TARGET, %error, "the login page could not be opened");
        }
    }
}

/// Writes the answer as its JSON line on stdout and returns the exit code: 1 for a failure, else 0.
fn answer(answer: &Answer) -> i32 {
    let mut out = io::stdout().lock();
    let written = out.write_all(answer.line().as_bytes()).and_then(|()| out.flush());
    if let Err(error) = written {
        tracing::error!(target: TARGET, %error, "the answer couldn't be written");
        return 1;
    }
    match answer {
        Answer::Failed(_) => 1,
        _ => 0,
    }
}

fn without_query(url: &str) -> &str {
    url.split(['?', '#']).next().unwrap_or_default()
}
