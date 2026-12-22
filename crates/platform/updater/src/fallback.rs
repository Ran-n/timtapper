/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:15:10.032483
+ Revised: 	2026/12/22 19:15:10.032483
*/

//! Trying the offers in order: an offer whose signature or hash is refused is set aside, and the next one, from the
//! other forge or an older version, is tried. Nothing unsigned is ever installed: only a refused offer moves on.

use crate::check::Offer;

/// Calls `attempt` on each offer, newest first, until one succeeds. An error that `refused` accepts (a signature or a
/// hash that doesn't verify) is logged and the next offer is tried; any other error ends the search at once, since
/// the next offer would hit the same network, disk or cancel.
///
/// Returns the index of the offer that succeeded with its value, or the first refusal when every offer was refused,
/// or `None` when there was no offer at all.
pub fn first_accepted<T, E>(
    offers: &[Offer],
    mut attempt: impl FnMut(&Offer) -> Result<T, E>,
    refused: impl Fn(&E) -> bool,
) -> Option<Result<(usize, T), E>> {
    let mut first_refusal = None;
    for (index, offer) in offers.iter().enumerate() {
        match attempt(offer) {
            Ok(value) => return Some(Ok((index, value))),
            Err(error) if refused(&error) => {
                tracing::warn!(
                    target: "timtapper::update",
                    version = %offer.release.version,
                    "a release didn't verify: the next one is tried"
                );
                first_refusal.get_or_insert(error);
            }
            Err(error) => return Some(Err(error)),
        }
    }
    first_refusal.map(Err)
}
