/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 00:38:57.106277
+ Revised: 	2026/12/23 15:00:25.602919
*/

//! The live follower (item 52), mounted once at the app's root so it runs on any screen (and in the background on
//! Windows): each fifteen minutes it reads the entered TCG+ events, imports those starting today (asking first when a
//! hand-made event may be one), and every running stored event is checked every `LIVE_EVERY`, posting its round and
//! end notices. The event screen only shows that it follows (`LiveWatch`); it never checks by itself. The decisions
//! are in `driver.rs`; this file is the Dioxus side: the store, the notices, the clock and the wait.

use std::rc::Rc;

use dioxus::prelude::*;
use futures_util::{
    StreamExt,
    future::{Either, select},
};
use timtapper_clock::{now_unix, today_local};
use timtapper_events::EventStore;
use timtapper_ui_shared::{Appearance, LocalFuture, Notifier, Services, use_appearance, use_notifier, use_services};

use crate::driver::{Clock, Follower, Note, Surface};
use crate::front_override;
use crate::labels::live_text;
use crate::port::{LiveUpdate, TcgPlusPort, port};
use crate::schedule::running_today;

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
}

/// The follower's wake: sent when an event screen opens, so its step runs at once instead of when its wait ends.
#[derive(Clone, Copy)]
pub struct Wake(pub Coroutine<()>);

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
    };
    let port = port();
    // runs once, at the root: the follower outlives every screen
    let wake = use_coroutine(move |woken: UnboundedReceiver<()>| {
        let (port, host) = (port.clone(), host.clone());
        async move {
            if let Some(port) = port {
                follow(port, host, woken).await;
            }
        }
    });
    use_context_provider(|| Wake(wake));
}

/// The follower's loop: one step of work, then the wait the step asks for, cut short by a wake (an event screen opened).
async fn follow(port: Rc<dyn TcgPlusPort>, host: Host, mut woken: UnboundedReceiver<()>) {
    let mut follower = Follower::new(Rc::clone(&port), host, SystemClock);
    loop {
        let wait = follower.step().await;
        if let Either::Right((Some(()), _)) = select(port.wait(wait), woken.next()).await {
            follower.hurry();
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
        Box::pin(in_front())
    }
}

/// The page script answering whether the app is in front: shown (Android pauses the web view, Windows hides a
/// minimised window's page) and holding the focus (another window isn't in front).
const IN_FRONT_SCRIPT: &str = "dioxus.send(document.visibilityState === 'visible' && document.hasFocus());";

/// Whether the person is looking at the app. When it can't be told, they're taken not to be, so the notice still
/// reaches them as a system notification.
async fn in_front() -> bool {
    if let Some(front) = front_override::forced() {
        return front;
    }
    match document::eval(IN_FRONT_SCRIPT).recv::<bool>().await {
        Ok(front) => front,
        Err(why) => {
            tracing::warn!(error = %why, "couldn't tell whether the app is in front; the system notice goes out too");
            false
        }
    }
}
