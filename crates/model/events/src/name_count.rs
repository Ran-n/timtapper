/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 00:37:37.163612
+ Revised: 	2026/12/23 00:59:26.739431
*/

//! A stored opponent's name and how many rounds carry it: what the round editor's suggestions are made from. The
//! names are other people's personal data: they stay on the device and are never logged.

/// One spelling of an opponent's name, with its TCG+ member number when a round has one, and the number of rounds
/// (byes excluded) that hold exactly this name and number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameCount {
    /// The name as stored (trimmed, not blank).
    pub name: String,
    /// The member number the rounds with this name carry, when they carry one.
    pub member: Option<String>,
    /// How many rounds hold this name and member number.
    pub count: u32,
}
