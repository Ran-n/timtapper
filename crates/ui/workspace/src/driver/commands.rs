/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:41:56.652485
+ Revised: 	2026/12/27 06:08:12.208653
*/

//! The command channel: a script on the page queues each `window.timtapperDriver(command)` call and sends it to
//! Rust, which answers in order.
//!
//! Commands: `appearance {lang?, theme?, mode?}`; `reset` (the demo events, filters, tab and scroll positions
//! forgotten, dialogs closed, screens rebuilt as the state's next `generation`; replies the newest event's id); `clear` (every event
//! deleted); `event {id}` (as stored); `go {route}`; `close` (the picker, the confirm dialog and the full-screen
//! logo dismissed);
//! `dialogs`; `shared` (the files shared so far); `shared_file {index}` (one's bytes, base64); `real_share {on}` (hand
//! files to the platform again, or record them); `updates {status, task?, error?}` (the updater's state as the
//! screens see it, [`super::updates`]).

use dioxus::prelude::*;
use serde_json::{Value, json};
use timtapper_events::EventStore;
use timtapper_i18n::Lang;
use timtapper_prefs::{
    EVENT_SWISS_ROUNDS, OPEN_ROUNDS, PICKER_COLORS, PICKER_QUERY, PICKER_SET, SIMULATOR_PLAYERS, SIMULATOR_RECORD,
    SIMULATOR_ROUNDS, STANDINGS_ALL, STANDINGS_OPEN, STANDINGS_ROUND, STATS_VIEW, TAB, TCG_PLUS_LIVE_PREFIX, TOPS_OPEN,
};
use timtapper_share_sheet::Handover;
use timtapper_ui_shared::{
    Appearance, Confirmer, FilterScope, Mode, Picker, Services, Showcase, Updates, get_theme, remember_filters,
    use_appearance, use_confirmer, use_picker, use_services, use_showcase, use_updates,
};

use super::{demo, json::event_json};

/// The page's half: queues calls, sends them, resolves each with its reply.
const BRIDGE: &str = r"
const waiting = [];
window.timtapperDriver = (command) => new Promise((resolve) => { waiting.push(resolve); dioxus.send(command); });
while (true) {
    const reply = await dioxus.recv();
    const resolve = waiting.shift();
    if (resolve) resolve(reply);
}
";

/// The route a test asked for, followed by [`super::DriverState`] inside the router.
#[derive(Clone, Copy)]
pub struct Goto(pub Signal<Option<String>>);

/// The screens' generation, which [`super::DriverState`] reports so a test knows a reset has rebuilt them.
#[derive(Clone, Copy)]
pub struct Generation(pub Signal<u32>);

/// What the commands act on.
#[derive(Clone)]
struct Hands {
    services: Services,
    appearance: Appearance,
    confirmer: Confirmer,
    picker: Picker,
    showcase: Showcase,
    updates: Option<Updates>,
    generation: Signal<u32>,
    goto: Signal<Option<String>>,
}

/// Starts the channel; returns the screens' generation.
pub fn use_commands() -> u32 {
    let generation = use_context_provider(|| Generation(Signal::new(0))).0;
    let goto = use_context_provider(|| Goto(Signal::new(None)));
    let hands = Hands {
        services: use_services(),
        appearance: use_appearance(),
        confirmer: use_confirmer(),
        picker: use_picker(),
        showcase: use_showcase(),
        updates: use_updates(),
        generation,
        goto: goto.0,
    };
    use_hook(move || {
        spawn(serve(hands));
    });
    generation()
}

async fn serve(hands: Hands) {
    let mut channel = document::eval(BRIDGE);
    tracing::info!("driver: listening");
    loop {
        let command = match channel.recv::<Value>().await {
            Ok(command) => command,
            Err(e) => {
                tracing::error!(error = ?e, "driver: the command channel closed");
                return;
            }
        };
        let reply = match hands.run(&command) {
            Ok(result) => json!({"ok": true, "result": result}),
            Err(error) => {
                tracing::error!(%error, %command, "driver: command failed");
                json!({"ok": false, "error": error})
            }
        };
        if let Err(e) = channel.send(reply) {
            tracing::error!(error = ?e, "driver: reply not sent");
            return;
        }
    }
}

impl Hands {
    fn run(&self, command: &Value) -> Result<Value, String> {
        let text = |key: &str| command.get(key).and_then(Value::as_str);
        match text("cmd").unwrap_or_default() {
            "appearance" => self.set_appearance(text("lang"), text("theme"), text("mode")),
            "reset" => self.reset(),
            "clear" => self.clear().map(|()| Value::Null),
            "event" => self.event(command.get("id").and_then(Value::as_i64)),
            "go" => self.go(text("route")),
            "close" => Ok(self.close()),
            "dialogs" => Ok(json!({
                "confirm": self.confirmer.asking(),
                "picker": self.picker.showing(),
                "showcase": self.showcase.showing(),
            })),
            "shared" => Ok(shared()),
            "shared_file" => shared_file(command.get("index").and_then(Value::as_u64)),
            "real_share" => {
                let real = command.get("on").and_then(Value::as_bool).unwrap_or(true);
                timtapper_share_sheet::set_handover(if real { Handover::Real } else { Handover::Recorded });
                Ok(Value::Null)
            }
            "notices" | "notice_real" | "front" | "permission_asks" => super::notices::run(command),
            // as after an update from a version that read no event again by itself
            "forget_reading_since" => {
                self.services
                    .settings
                    .set(timtapper_prefs::TCG_PLUS_READING_SINCE, "")?;
                Ok(Value::Null)
            }
            "updates" => super::updates::set(self.updates.as_ref(), command),
            other => Err(format!("unknown command {other:?}")),
        }
    }

    fn set_appearance(&self, lang: Option<&str>, theme: Option<&str>, mode: Option<&str>) -> Result<Value, String> {
        if let Some(code) = lang {
            let lang = Lang::from_code(code).ok_or_else(|| format!("no language {code:?}"))?;
            let mut signal = self.appearance.lang;
            signal.set(lang);
        }
        if let Some(key) = theme {
            let mut signal = self.appearance.theme;
            signal.set(get_theme(Some(key)));
        }
        if let Some(key) = mode {
            let mut signal = self.appearance.mode;
            signal.set(Mode::from_key(Some(key)));
        }
        Ok(Value::Null)
    }

    fn reset(&self) -> Result<Value, String> {
        self.close();
        self.clear()?;
        let newest = self.services.write(demo::seed).map_err(|e| e.to_string())?;
        self.forget_settings()?;
        // each test starts at the top: the scroll positions remembered for the tabs are forgotten
        document::eval("const m = window.__timtapperScroll; if (m) { m.at = {}; m.path = null; m.y = 0; }");
        let (mut goto, mut generation) = (self.goto, self.generation);
        goto.set(Some("/events".into()));
        generation += 1;
        Ok(json!(newest))
    }

    /// Clears what the screens remember between runs, so each reset starts the same: the filters, the simulator and
    /// standings (a test that left one behind would change the next test's pictures), the picker, the tab, the TCG+
    /// import queue and account, and the live notices (the demo's too).
    fn forget_settings(&self) -> Result<(), String> {
        let settings = &self.services.settings;
        for scope in [FilterScope::Events, FilterScope::Stats] {
            remember_filters(settings.as_ref(), scope, &timtapper_stats::Filters::default())?;
        }
        settings.set(timtapper_prefs::EVENTS_FILTERS_OPEN, "false")?;
        for key in [
            SIMULATOR_PLAYERS,
            SIMULATOR_RECORD,
            SIMULATOR_ROUNDS,
            EVENT_SWISS_ROUNDS,
            STATS_VIEW,
            timtapper_prefs::STATS_MATCHUPS_ORDER,
            timtapper_prefs::STATS_MATCHUPS_MIN,
            timtapper_prefs::STATS_OPPONENTS_ORDER,
            timtapper_prefs::STATS_OPPONENTS_MIN,
            TOPS_OPEN,
            STANDINGS_OPEN,
            STANDINGS_ROUND,
            STANDINGS_ALL,
            PICKER_QUERY,
            PICKER_COLORS,
            PICKER_SET,
            OPEN_ROUNDS,
            timtapper_prefs::TCG_PLUS_QUEUE,
            timtapper_prefs::TCG_PLUS_RUN_GOING,
            timtapper_prefs::TCG_PLUS_NAME,
            timtapper_prefs::TCG_PLUS_MEMBER,
            timtapper_prefs::TCG_PLUS_LIVE_NOTICES,
        ] {
            settings.set(key, "")?;
        }
        super::notices::forget();
        settings.set(TAB, "events")?;
        Ok(())
    }

    fn clear(&self) -> Result<(), String> {
        let ids: Vec<i64> = self
            .services
            .read(|store| {
                store
                    .events()
                    .map(|events| events.iter().map(|event| event.id).collect())
            })
            .map_err(|e| e.to_string())?;
        self.services
            .write(|store| {
                for id in &ids {
                    store.delete_event(*id)?;
                }
                Ok(())
            })
            .map_err(|e| e.to_string())?;
        // a deleted event's live state goes with it: its id can be given to the next event
        for id in ids {
            self.services.settings.set(&format!("{TCG_PLUS_LIVE_PREFIX}{id}"), "")?;
        }
        Ok(())
    }

    fn event(&self, id: Option<i64>) -> Result<Value, String> {
        let id = id.ok_or("event needs an id")?;
        let event = self.services.read(|store| store.event(id)).map_err(|e| e.to_string())?;
        Ok(event_json(&event))
    }

    fn go(&self, route: Option<&str>) -> Result<Value, String> {
        let route = route.ok_or("go needs a route")?;
        let mut goto = self.goto;
        goto.set(Some(route.to_owned()));
        Ok(Value::Null)
    }

    fn close(&self) -> Value {
        if self.picker.showing().is_some() {
            self.picker.dismiss();
        }
        if self.confirmer.asking().is_some() {
            self.confirmer.answer_no();
        }
        self.showcase.close();
        Value::Null
    }
}

/// The `index`th shared file's bytes, base64.
fn shared_file(index: Option<u64>) -> Result<Value, String> {
    use base64::Engine as _;
    let index = index
        .and_then(|i| usize::try_from(i).ok())
        .ok_or("shared_file needs an index")?;
    let bytes = timtapper_share_sheet::shared_bytes(index).ok_or_else(|| format!("no shared file {index}"))?;
    Ok(json!(base64::engine::general_purpose::STANDARD.encode(bytes)))
}

fn shared() -> Value {
    let files = timtapper_share_sheet::shared();
    Value::Array(
        files
            .into_iter()
            .map(|(name, size)| json!({"name": name, "size": size}))
            .collect(),
    )
}
