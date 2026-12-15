/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/13 20:42:42.394771
+ Revised: 	2026/12/13 20:42:42.394771
*/

//! A licence's text, read in place: About's own licence and every one the Credits page names. Each text is an asset fetched
//! when its section first opens (`packaging/licences.py` writes them), so none weighs on the start.

use dioxus::prelude::*;
use timtapper_ui_shared::use_appearance;

/// A licence's text, read in place: fetched the first time its section opens.
#[component]
pub fn LicenceText(title: String, url: String, #[props(default)] html: bool, testid: String) -> Element {
    let appearance = use_appearance();
    let mut text = use_signal(|| None::<Result<String, String>>);
    let open = move |_| {
        if text.peek().is_none() {
            let url = url.clone();
            spawn(async move { text.set(Some(fetch_text(&url).await)) });
        }
    };
    rsx! {
        details { class: "licence", "data-testid": "{testid}", ontoggle: open,
            summary { "{title}" }
            match text() {
                None => rsx! { p { class: "text muted", {appearance.tr("Opening…")} } },
                Some(Ok(body)) if html => rsx! { div { class: "licence-body", dangerous_inner_html: body } },
                Some(Ok(body)) => rsx! { pre { class: "licence-body", "{body}" } },
                Some(Err(error)) => {
                    tracing::warn!(%error, "a licence text didn't open");
                    rsx! { p { class: "text error", role: "alert", {appearance.tr("Could not open this text")} } }
                }
            }
        }
    }
}

/// The text at `url`, one of the app's own assets.
async fn fetch_text(url: &str) -> Result<String, String> {
    let quoted = serde_json::to_string(url).map_err(|e| e.to_string())?;
    let script = format!(
        "try {{ const r = await fetch({quoted}); if (!r.ok) throw new Error('HTTP ' + r.status); \
         dioxus.send({{ text: await r.text() }}); }} catch (e) {{ dioxus.send({{ error: String(e) }}); }}"
    );
    let answer: serde_json::Value = document::eval(&script).recv().await.map_err(|e| e.to_string())?;
    match (answer.get("text"), answer.get("error")) {
        (Some(serde_json::Value::String(text)), _) => Ok(text.clone()),
        (_, Some(error)) => Err(error.to_string()),
        _ => Err("no answer".into()),
    }
}
