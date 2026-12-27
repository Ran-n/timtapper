/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 00:38:57.106277
+ Revised: 	2026/12/27 06:08:11.255452
*/

//! The live follower (item 52), mounted once at the app's root so it runs on any screen (and in the background on
//! Windows): each fifteen minutes it reads the entered TCG+ events, imports those starting today (asking first when a
//! hand-made event may be one), every running stored event is checked every `LIVE_EVERY`, posting its round and end
//! notices, and the past ones that may have changed are read again, one per step (`stale.rs`). The event screen only shows that it follows (`LiveWatch`); it never checks by itself. The decisions
//! are in `driver.rs`; this file is the Dioxus side: the store, the notices, the clock and the wait.

use std::{pin::pin, rc::Rc, time::Duration};

use dioxus::prelude::*;
use futures_util::{
    StreamExt,
    future::{Either, select},
};
use timtapper_clock::{now_local_stamp, now_unix, today_local, unix_of_utc_stamp};
use timtapper_events::{EventStore, StandingRow};
use timtapper_ui_shared::{Appearance, LocalFuture, Notifier, Services, use_appearance, use_notifier, use_services};

use crate::driver::{Clock, Follower, Note, Surface};
use crate::front_override;
use crate::hold::Hold;
use crate::keep_running::use_keep_running;
use crate::labels::live_text;
use crate::port::{LiveUpdate, TcgPlusPort, port};
use crate::schedule::running_today;
use crate::stale::{Names, due, due_when_opened};

/// The stored events being followed now, shared with the event screens (`LiveWatch` reads it).
#[derive(Clone, Copy)]
pub struct Following(pub Signal<Vec<i64>>);

/// What the follower works with: the notices, the app's services, and the list it publishes.
#[derive(Clone)]
struct Host {
    notifier: Notifier,
    appearance: Appearance,
    services: Services,
    following: Signal<Vec<i64>>,
    hold: Signal<Hold>,
    port: Option<Rc<dyn TcgPlusPort>>,
}

/// The system clock, read at each use.
struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> i64 {
        now_unix()
    }

    fn today(&self) -> String {
        today_local()
    }

    fn wall(&self) -> i64 {
        unix_of_utc_stamp(&now_local_stamp()).unwrap_or_default()
    }
}

/// The follower's wake: the event whose screen opened, so its step runs at once instead of when its wait ends.
#[derive(Clone, Copy)]
pub struct Wake(pub Coroutine<i64>);

/// Starts the follower and provides `Following` and `Wake` to the whole app. Call it once, in the root component, not
/// in a sibling of the router: a context a sibling provides is not visible to the screens. Without a port (the web)
/// the loop does nothing.
pub fn use_live_follower() {
    let following = use_context_provider(|| Following(Signal::new(Vec::new()))).0;
    let host = Host {
        notifier: use_notifier(),
        appearance: use_appearance(),
        services: use_services(),
        following,
        hold: use_signal(|| Hold::Rest),
        port: port(),
    };
    let hold = host.hold;
    let port = host.port.clone();
    // runs once, at the root: the follower outlives every screen
    let wake = use_coroutine(move |woken: UnboundedReceiver<i64>| {
        let (port, host) = (port.clone(), host.clone());
        async move {
            if let Some(port) = port {
                follow(port, host, woken).await;
            }
        }
    });
    use_context_provider(|| Wake(wake));
    use_keep_running(hold);
}

/// The follower's loop: one step of work, then the wait the step asks for, cut short by a wake (an event screen opened).
async fn follow(port: Rc<dyn TcgPlusPort>, host: Host, mut woken: UnboundedReceiver<i64>) {
    let mut follower = Follower::new(Rc::clone(&port), host, SystemClock);
    loop {
        let wait = follower.step().await;
        if let Either::Right((Some(event), _)) = select(port.wait(wait), woken.next()).await {
            follower.opened(event);
        }
    }
}

impl Surface for Host {
    fn running(&self, today: &str) -> Vec<i64> {
        self.services.read(|store| {
            store
                .events()
                .map(|events| running_today(&events, today))
                .unwrap_or_default()
        })
    }

    fn stale(&self, moment: (i64, &str), since: i64) -> Vec<i64> {
        self.services.read(|store| {
            let events = store.events().unwrap_or_default();
            let standings = store.all_standings().unwrap_or_default();
            let names = |id| names_in(standings.get(&id).map_or(&[], Vec::as_slice));
            let stale = events.iter().filter(|event| due(event, names(event.id), moment, since));
            stale.map(|event| event.id).collect()
        })
    }

    fn stale_when_opened(&self, event: i64, now: i64) -> bool {
        self.services
            .read(|store| store.event(event).is_ok_and(|event| due_when_opened(&event, now)))
    }

    fn hold(&self, hold: Hold) {
        let mut signal = self.hold;
        if *signal.peek() != hold {
            signal.set(hold);
        }
    }

    fn publish(&self, following: Vec<i64>) {
        let mut signal = self.following;
        signal.set(following);
    }

    fn refresh(&self) {
        self.services.refresh();
    }

    fn imported(&self, title: &str) {
        let text = self.appearance.with_tr(|tr| format!("{}: {}", tr("Imported"), title));
        self.notifier.info(text);
    }

    fn asked(&self) {
        self.notifier
            .info(self.appearance.tr("Your TCG+ event today may already be here: merge?"));
    }

    fn note(&self, update: &LiveUpdate) -> Note {
        let (text, channel, title) = self
            .appearance
            .with_tr(|tr| (live_text(update, tr), tr("Live events"), tr("Bandai TCG+ event")));
        Note { text, channel, title }
    }

    fn show(&self, text: &str) {
        self.notifier.info(text.to_owned());
    }

    fn in_front(&self) -> LocalFuture<bool> {
        Box::pin(in_front(self.port.clone()))
    }
}

/// Whether an event's stored standings (every round's) have any name.
fn names_in(rows: &[(u32, StandingRow)]) -> Names {
    if !rows.is_empty() && rows.iter().all(|(_, row)| row.player_name.trim().is_empty()) {
        Names::Missing
    } else {
        Names::Known
    }
}

/// The page script answering whether the app is in front: shown (Windows hides a minimised window's page) and holding the
/// focus (another window isn't in front).
const IN_FRONT_SCRIPT: &str = "dioxus.send(document.visibilityState === 'visible' && document.hasFocus());";
/// How long the page may take to answer: one that is shown does at once.
const ANSWERS_WITHIN: Duration = Duration::from_secs(3);

/// Whether the person is looking at the app. When it can't be told, they're taken not to be, so the notice still
/// reaches them as a system notification. Android's activity answers for itself: with the screen off its page never did,
/// and the follower waited for good (a Redmi with Android 11, 2026-12-27).
async fn in_front(port: Option<Rc<dyn TcgPlusPort>>) -> bool {
    if let Some(front) = front_override::forced() {
        return front;
    }
    let Some(port) = port else {
        return false;
    };
    if let Some(shown) = port.on_screen() {
        return shown;
    }
    let mut page = document::eval(IN_FRONT_SCRIPT);
    let answer = pin!(page.recv::<bool>());
    match select(answer, port.wait(ANSWERS_WITHIN)).await {
        Either::Left((Ok(front), _)) => front,
        Either::Left((Err(why), _)) => {
            tracing::warn!(error = %why, "couldn't tell whether the app is in front; the system notice goes out too");
            false
        }
        Either::Right(_) => {
            tracing::warn!("the page didn't say whether the app is in front; the system notice goes out too");
            false
        }
    }
}
