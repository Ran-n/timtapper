/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/13 20:42:42.394771
+ Revised: 	2026/12/20 17:52:56.439659
*/

//! A licence's text, read in place: About's own licence and the third-party ones under it (`third_party.rs`). Each text is an asset
//! fetched when its section first opens (`packaging/licences.py` writes them), so none weighs on the start.

use dioxus::{core::spawn_forever, prelude::*};
use timtapper_ui_shared::{InFlight, focus_test_id, use_appearance};

/// How a licence's text is shown: as plain text, or as HTML from the app's own asset (the Rust crates' list).
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum LicenceBody {
    #[default]
    Text,
    Html,
}

/// What [`LicenceText`] shows.
#[derive(Props, Clone, PartialEq)]
pub struct LicenceTextProps {
    /// The section's summary.
    title: String,
    /// The text's asset.
    url: String,
    #[props(default)]
    body: LicenceBody,
    testid: String,
    /// What follows the text.
    #[props(default)]
    children: Element,
}

/// A licence's text, read in place: fetched the first time its section opens. Opening it again while the fetch runs
/// starts no second one, and a text already read is shown as it was. A failed fetch is shown with a Try again button,
/// which fetches the text again and keeps the focus on the section (the button is gone while the text is fetched).
/// `children` follow the text, inside the section.
#[component]
pub fn LicenceText(props: LicenceTextProps) -> Element {
    let LicenceTextProps {
        title,
        url,
        body,
        testid,
        children,
    } = props;
    let appearance = use_appearance();
    let text = use_signal(|| None::<Result<String, String>>);
    let busy = InFlight::new(use_signal(|| false));
    let mut section = use_signal(|| Section::Closed);
    let summary_id = format!("{testid}-summary");
    let open = {
        let url = url.clone();
        move |_| {
            // a toggle event comes on closing too: the section's state flips with each one, so it is tracked here
            let now = section().toggled();
            section.set(now);
            if now == Section::Open {
                begin(text, busy, &url);
            }
        }
    };
    let retry = Callback::new(move |()| {
        begin(text, busy, &url);
        focus_test_id(&summary_id);
    });
    rsx! {
        details { class: "licence", "data-testid": "{testid}", ontoggle: open,
            summary { "data-testid": "{testid}-summary", "{title}" }
            match text() {
                None => rsx! { p { class: "text muted", {appearance.tr("Opening…")} } },
                Some(Ok(shown)) => rsx! { LicenceShown { title: title.clone(), shown, body } },
                Some(Err(_)) => rsx! { LicenceError { retry } },
            }
            {children}
        }
    }
}

/// The text read: a scrollable region, which a keyboard reaches by its tab stop and reads by its name.
#[component]
fn LicenceShown(title: String, shown: String, body: LicenceBody) -> Element {
    match body {
        LicenceBody::Html => rsx! {
            div { class: "licence-body", tabindex: "0", role: "region", "aria-label": "{title}", dangerous_inner_html: shown }
        },
        LicenceBody::Text => rsx! {
            pre { class: "licence-body", tabindex: "0", role: "region", "aria-label": "{title}", "{shown}" }
        },
    }
}

/// Whether a licence's section is open: a toggle event flips it, on closing as on opening.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Section {
    Closed,
    Open,
}

impl Section {
    /// The state after a toggle event.
    #[must_use]
    fn toggled(self) -> Self {
        match self {
            Self::Closed => Self::Open,
            Self::Open => Self::Closed,
        }
    }
}

/// A text that didn't open: why, and a button that fetches it again.
#[component]
fn LicenceError(retry: Callback<()>) -> Element {
    let appearance = use_appearance();
    rsx! {
        p { class: "text error", role: "alert", {appearance.tr("Could not open this text")} }
        button { class: "outlined-button", "data-testid": "licence-retry", onclick: move |_| retry.call(()),
            {appearance.tr("Try again")}
        }
    }
}

/// Whether a text has to be fetched: when none has been read yet, or the last try failed (a text read is kept).
fn needs_fetch(state: Option<&Result<String, String>>) -> bool {
    !matches!(state, Some(Ok(_)))
}

/// Starts the fetch of `url` into `text`, unless a text is read already or one is still running. A failed text is
/// cleared first, so the screen shows it is being opened again.
fn begin(mut text: Signal<Option<Result<String, String>>>, busy: InFlight, url: &str) {
    if !needs_fetch(text.peek().as_ref()) {
        return;
    }
    let Some(claim) = busy.claim() else {
        return;
    };
    text.set(None);
    let url = url.to_owned();
    // spawn_forever, not spawn: the fetch may still be running when Settings is left
    spawn_forever(async move {
        let _claim = claim;
        let outcome = fetch_text(&url).await;
        if let Err(error) = &outcome {
            tracing::warn!(%error, "a licence text didn't open");
        }
        store_outcome(text, outcome);
    });
}

/// Stores a fetch's outcome. When the screen went meanwhile, the signal is gone with it: nothing is shown, and the text
/// is fetched again the next time the licence is opened, so the outcome is only logged.
fn store_outcome(mut text: Signal<Option<Result<String, String>>>, outcome: Result<String, String>) {
    match text.try_write() {
        Ok(mut slot) => *slot = Some(outcome),
        Err(why) => tracing::info!(error = ?why, "a licence text was read after its screen went"),
    }
}

/// The text at `url`, one of the app's own assets.
async fn fetch_text(url: &str) -> Result<String, String> {
    let answer: serde_json::Value = document::eval(&fetch_script(url))
        .recv()
        .await
        .map_err(|e| e.to_string())?;
    match (answer.get("text"), answer.get("error")) {
        (Some(serde_json::Value::String(text)), _) => Ok(text.clone()),
        (_, Some(error)) => Err(error.to_string()),
        _ => Err("no answer".into()),
    }
}

/// The page script that fetches `url` and answers its text, or the error, through `dioxus.send`. The URL is a
/// JavaScript literal.
#[must_use]
fn fetch_script(url: &str) -> String {
    let quoted = timtapper_ui_shared::js_string(url);
    format!(
        "try {{ const r = await fetch({quoted}); if (!r.ok) throw new Error('HTTP ' + r.status); \
         dioxus.send({{ text: await r.text() }}); }} catch (e) {{ dioxus.send({{ error: String(e) }}); }}"
    )
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use dioxus::prelude::*;

    use super::{LicenceBody, LicenceShown, LicenceText, Section, fetch_script, needs_fetch, store_outcome};

    #[test]
    fn the_asset_url_is_a_quoted_literal_in_the_fetch_script() {
        let script = fetch_script("/assets/licences/OFL.txt");
        assert!(
            script.contains("fetch(\"\\u002fassets\\u002flicences\\u002fOFL\\u002etxt\")"),
            "{script}"
        );
        let hostile = fetch_script("x'); alert(1); //");
        assert!(!hostile.contains("alert(1);"), "{hostile}");
    }

    type Slot = Signal<Option<Result<String, String>>>;

    thread_local! {
        /// The signal the test's screen made, kept past its drop to show what a late read finds.
        static SLOT: RefCell<Option<Slot>> = const { RefCell::new(None) };
    }

    #[component]
    fn Screen() -> Element {
        let text: Slot = use_signal(|| None);
        SLOT.with_borrow_mut(|slot| *slot = Some(text));
        rsx! { "screen" }
    }

    #[test]
    fn a_text_read_after_its_screen_went_is_dropped_without_a_panic() {
        let mut dom = VirtualDom::new(Screen);
        dom.rebuild_in_place();
        let text = SLOT.with_borrow(|slot| *slot).expect("the screen made its signal");
        drop(dom);
        store_outcome(text, Ok("licence".into()));
        assert!(text.try_peek().is_err(), "the signal is gone with its screen");
    }

    #[test]
    fn a_text_read_is_kept_and_anything_else_is_fetched_again() {
        assert!(needs_fetch(None));
        assert!(needs_fetch(Some(&Err("HTTP 404".into()))));
        assert!(!needs_fetch(Some(&Ok("licence".into()))));
    }

    #[test]
    fn a_failed_text_offers_a_retry_in_the_users_language() {
        #[component]
        fn Failed() -> Element {
            rsx! { super::LicenceError { retry: Callback::new(|()| {}) } }
        }
        let html = timtapper_ui_shared::test_support::render(|| {
            rsx! { timtapper_ui_shared::test_support::Harness { setup: timtapper_ui_shared::test_support::Setup::new(), Failed {} } }
        });
        assert!(html.contains("data-testid=\"licence-retry\""), "{html}");
        assert!(html.contains("Try again"), "{html}");
        assert!(html.contains("role=\"alert\""), "{html}");
    }

    #[test]
    fn a_toggle_flips_the_section_so_only_opening_it_fetches() {
        assert_eq!(Section::Closed.toggled(), Section::Open, "opening starts the fetch");
        assert_eq!(Section::Open.toggled(), Section::Closed, "closing starts none");
    }

    #[test]
    fn the_summary_carries_an_id_so_a_failed_retry_can_keep_the_focus_on_the_section() {
        let html = timtapper_ui_shared::test_support::render(|| {
            rsx! {
                timtapper_ui_shared::test_support::Harness {
                    setup: timtapper_ui_shared::test_support::Setup::new(),
                    LicenceText { title: "MIT".to_owned(), url: "/licences/mit.txt".to_owned(), testid: "licence-mit".to_owned() }
                }
            }
        });
        assert!(html.contains("data-testid=\"licence-mit-summary\""), "{html}");
        assert!(!html.contains("licence-retry"), "nothing failed yet: {html}");
    }

    use timtapper_ui_shared::test_support::render;

    #[test]
    fn a_licence_text_is_a_named_region_a_keyboard_can_reach() {
        let html = render(
            || rsx! { LicenceShown { title: "MIT licence".to_owned(), shown: "text".to_owned(), body: LicenceBody::Text } },
        );
        assert!(html.contains("tabindex=\"0\""), "{html}");
        assert!(html.contains("role=\"region\""), "{html}");
        assert!(html.contains("aria-label=\"MIT licence\""), "{html}");
    }

    #[test]
    fn an_html_licence_text_is_a_named_region_a_keyboard_can_reach() {
        let html = render(
            || rsx! { LicenceShown { title: "Crates".to_owned(), shown: "<p>x</p>".to_owned(), body: LicenceBody::Html } },
        );
        assert!(html.contains("tabindex=\"0\""), "{html}");
        assert!(html.contains("aria-label=\"Crates\""), "{html}");
    }
}
