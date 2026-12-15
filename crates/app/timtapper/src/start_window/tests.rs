/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 11:16:46.646314
+ Revised: 	2026/12/15 11:36:56.272877
*/

//! The window's one reveal: the page's signal and the fallback timer both ask, and only the first one uncloaks.

use std::sync::atomic::AtomicBool;

use super::claim_reveal;

#[test]
fn the_first_reveal_claims_it_and_later_ones_do_nothing() {
    let cloaked = AtomicBool::new(true);
    assert!(claim_reveal(&cloaked), "the first asker shows the window");
    assert!(!claim_reveal(&cloaked), "the second finds it shown already");
}

#[test]
fn a_window_not_cloaked_is_never_claimed() {
    let cloaked = AtomicBool::new(false);
    assert!(!claim_reveal(&cloaked));
}
