/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 13:00:41.302349
+ Revised: 	2026/12/15 13:00:41.302349
*/

//! A task that must not run twice at once: a second tap on Share, Export or Update while the first still draws the
//! file or downloads. The first tap claims the flag, the taps after it do nothing until the task ends, and the claim is
//! given back when it drops, so a task that panics can't leave its button waiting for ever.

use dioxus::prelude::*;

/// The flag a task marks itself with while it runs.
#[derive(Clone, Copy, PartialEq)]
pub struct InFlight(Signal<bool>);

impl InFlight {
    /// The flag `flag` holds: `true` while a task has claimed it.
    #[must_use]
    pub fn new(flag: Signal<bool>) -> Self {
        Self(flag)
    }

    /// The claim a task holds until it ends; `None` when another task holds the flag, so the tap does nothing.
    #[must_use]
    pub fn claim(self) -> Option<Claim> {
        let mut flag = self.0;
        if *flag.peek() {
            return None;
        }
        flag.set(true);
        Some(Claim(self.0))
    }
}

/// A task's claim on its flag: given back when the claim drops.
pub struct Claim(Signal<bool>);

impl Drop for Claim {
    fn drop(&mut self) {
        // a screen that has gone took its flag with it, so there is nothing left to give back
        let mut flag = self.0;
        if let Ok(mut held) = flag.try_write() {
            *held = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use dioxus::prelude::*;

    use super::InFlight;
    use crate::test_support::render;

    #[component]
    fn Claims() -> Element {
        let flag = InFlight::new(use_signal(|| false));
        let first = flag.claim();
        let claimed = first.is_some();
        let again = flag.claim().is_some();
        drop(first);
        let after = flag.claim().is_some();
        rsx! { "claimed:{claimed},again:{again},after:{after}" }
    }

    #[test]
    fn a_second_tap_does_nothing_until_the_task_ends() {
        let html = render(|| rsx! { Claims {} });
        assert!(html.contains("claimed:true,again:false,after:true"), "{html}");
    }
}
