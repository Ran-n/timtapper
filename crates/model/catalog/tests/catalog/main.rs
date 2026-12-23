/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:19.160773
+ Revised: 	2026/12/23 02:16:33.517700
*/

//! The leader catalogue's pure logic, ported from the Python app's `tests/catalog/`.

mod bundled;
mod codes;
mod limitless;
mod optcgapi;
mod portrait;
mod sets;
mod stage;
mod sync;

use timtapper_catalog::Leader;

/// The bundled catalogue the app ships.
pub const BUNDLED: &str = include_str!("../../../../../assets/data/leaders.json");

/// A leader with id `id`, `code`, `name`, its set read from the code, and `colors`.
pub fn leader(id: i64, code: &str, name: &str, colors: &[&str]) -> Leader {
    Leader {
        id,
        code: code.into(),
        name: name.into(),
        set_code: timtapper_catalog::set_code_of(code).map(Into::into),
        colors: colors.iter().map(|c| (*c).to_owned()).collect(),
    }
}
