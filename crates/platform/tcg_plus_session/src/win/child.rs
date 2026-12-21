/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:57:59.359342
+ Revised: 	2026/12/21 14:43:18.026754
*/

//! The sign-in window, run in the app's own child process (Windows): WebView2 through wry, in a tao window. It opens
//! TCG+'s page on its own profile, polls the session token once a second while the page is on TCG+'s host, and
//! answers once, on stdout: the token, a close (cancelled), or a failure. Its log lines go to stderr.

use std::io::{self, BufRead, Write};
use std::time::{Duration, Instant};

use tao::dpi::LogicalSize;
use tao::event::{Event, StartCause, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoop, EventLoopBuilder, EventLoopProxy};
use tao::window::{Window, WindowBuilder};
use wry::{WebContext, WebView, WebViewBuilder};

use crate::TARGET;
use crate::answer::Answer;
use crate::page::{parse_read, token_read_script, url_host};
use crate::request::Config;

const POLL: Duration = Duration::from_secs(1);
const WINDOW_SIZE: (f64, f64) = (980.0, 800.0);

/// What the window's loop is told from outside its thread.
#[derive(Debug)]
enum UserEvent {
    /// The token script's result, as the engine's JSON.
    ScriptResult(String),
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
    open(event_loop, &config)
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
fn open(event_loop: EventLoop<UserEvent>, config: &Config) -> i32 {
    let window = WindowBuilder::new()
        .with_title(&config.title)
        .with_inner_size(LogicalSize::new(WINDOW_SIZE.0, WINDOW_SIZE.1))
        .with_visible(!config.hidden)
        .build(&event_loop);
    let window = match window {
        Ok(window) => window,
        Err(error) => return answer(&Answer::Failed(format!("the window didn't open: {error}"))),
    };
    let mut context = WebContext::new(Some(config.profile.clone()));
    let webview = match build_webview(&window, &mut context, &config.url) {
        Ok(webview) => webview,
        Err(error) => return answer(&Answer::Failed(format!("the web view didn't open: {error}"))),
    };
    let proxy = event_loop.create_proxy();
    let host = config.host.clone();
    event_loop.run(move |event, _target, flow| {
        // the loop owns the window and the web view: they live until the process ends
        let _keep = (&window, &context);
        *flow = ControlFlow::WaitUntil(Instant::now() + POLL);
        match event {
            Event::NewEvents(StartCause::Init | StartCause::ResumeTimeReached { .. }) => {
                poll(&webview, &host, &proxy);
            }
            Event::UserEvent(UserEvent::ScriptResult(json)) => {
                if let Some(token) = parse_read(&json) {
                    std::process::exit(answer(&Answer::Token(token)));
                }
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

fn build_webview(window: &Window, context: &mut WebContext, url: &str) -> wry::Result<WebView> {
    WebViewBuilder::new_with_web_context(context)
        .with_url(url)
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

/// Asks the page for the token, if the window is on the sign-in host; the answer comes back to the loop.
fn poll(webview: &WebView, host: &str, proxy: &EventLoopProxy<UserEvent>) {
    let on_host = webview
        .url()
        .ok()
        .and_then(|url| url_host(&url))
        .is_some_and(|page| page == host);
    if !on_host {
        return;
    }
    let proxy = proxy.clone();
    let asked = webview.evaluate_script_with_callback(&token_read_script(host), move |json| {
        if proxy.send_event(UserEvent::ScriptResult(json)).is_err() {
            tracing::debug!(target: TARGET, "the window closed before the token was read");
        }
    });
    if let Err(error) = asked {
        tracing::warn!(target: TARGET, %error, "the token could not be asked for");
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
