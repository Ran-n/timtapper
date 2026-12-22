/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 23:36:12.754987
+ Revised: 	2026/12/23 00:18:05.584050
*/

//! The route history Back works from: the screens shown this session, so that going back stays inside the app (see
//! `back.rs`). Pure, so the rules are tested without a screen.

use crate::routes::Route;

/// The routes shown in this session, oldest first; the last is the screen on top.
///
/// The web's history can't tell whether the entry before the current one belongs to the app (a page opened from its
/// address has none), so the app keeps its own record. A replace is recorded as a new entry; the screens above the
/// tabs are only ever reached by a push or a load, so the answer stays right for them.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Trail(Vec<Route>);

impl Trail {
    /// Records that `route` is on screen: going back (the entry below it) drops the top, anything else adds one.
    pub fn visit(&mut self, route: &Route) {
        if self.0.last() == Some(route) {
            return;
        }
        let below = self.0.len().checked_sub(2).and_then(|at| self.0.get(at));
        if below == Some(route) {
            self.0.pop();
        } else {
            self.0.push(route.clone());
        }
    }

    /// Whether a screen was shown before the current one, so that going back stays inside the app.
    #[must_use]
    pub fn can_go_back(&self) -> bool {
        self.0.len() >= 2
    }
}

#[cfg(test)]
mod tests {
    use super::Trail;
    use crate::routes::Route;

    fn events() -> Route {
        Route::Events {}
    }

    fn event(id: i64) -> Route {
        Route::Event { id }
    }

    #[test]
    fn a_page_opened_from_its_address_has_no_screen_before_it() {
        let mut trail = Trail::default();
        trail.visit(&event(5));
        assert!(!trail.can_go_back());
    }

    #[test]
    fn a_push_from_a_tab_leaves_a_screen_to_go_back_to() {
        let mut trail = Trail::default();
        trail.visit(&events());
        trail.visit(&event(5));
        assert!(trail.can_go_back());
    }

    #[test]
    fn going_back_pops_the_screen_it_leaves() {
        let mut trail = Trail::default();
        trail.visit(&events());
        trail.visit(&event(5));
        trail.visit(&events());
        assert!(!trail.can_go_back());
        trail.visit(&event(6));
        assert!(trail.can_go_back());
    }

    #[test]
    fn a_repeated_route_is_not_recorded_twice() {
        let mut trail = Trail::default();
        trail.visit(&events());
        trail.visit(&events());
        assert!(!trail.can_go_back());
    }
}
