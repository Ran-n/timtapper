/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:02:26.300750
+ Revised: 	2026/12/05 21:44:37.551895
*/

//! Suggested names for new events: the type's numbered template (`"Local #{n}"`) filled with the next free number
//! for that type. Ported from `events/naming.py`.

const SLOT: &str = "{n}";

/// The number in `name` when it follows `template` (`"Local #3"` gives 3), else `None`. Everything in the template
/// but `{n}` is literal; the number is ASCII digits. A number too large for `u64` counts as none.
#[must_use]
pub fn numbered(template: &str, name: &str) -> Option<u64> {
    let (before, after) = template.split_once(SLOT)?;
    let digits = name.strip_prefix(before)?.strip_suffix(after)?;
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

/// `template` with the number after both the count of `names` (the events of that type) and the highest number
/// any of them already carries, so a deleted or renamed event never makes one repeat.
#[must_use]
pub fn suggest_name(template: &str, names: &[&str]) -> String {
    let used = names.iter().filter_map(|name| numbered(template, name));
    let count = u64::try_from(names.len()).unwrap_or(u64::MAX);
    let next = used.fold(count, u64::max).saturating_add(1);
    template.replace(SLOT, &next.to_string())
}
