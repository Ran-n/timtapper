/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 16:26:01.065304
+ Revised: 	2026/12/15 16:34:38.285366
*/

//! The file sink's re-entrancy guard. The file sink holds its lock while it writes a line; a panic inside that write runs
//! the panic hook on the same thread, and the hook logs, which would lock the file again and deadlock. The guard lets
//! the sink tell that it is already inside, so the nested line goes to standard error instead.

use std::cell::Cell;

thread_local! {
    /// Whether this thread is inside the file sink (holding the file's lock).
    static INSIDE: Cell<bool> = const { Cell::new(false) };
}

/// Marks this thread as inside the file sink until dropped.
pub(super) struct InFile;

impl InFile {
    /// Enters the file sink; `None` when this thread is inside it already.
    pub(super) fn enter() -> Option<Self> {
        INSIDE.with(|inside| if inside.replace(true) { None } else { Some(Self) })
    }
}

impl Drop for InFile {
    fn drop(&mut self) {
        INSIDE.with(|inside| inside.set(false));
    }
}

#[cfg(test)]
mod tests {
    use super::InFile;

    #[test]
    fn the_file_sink_is_refused_to_a_nested_entry_and_left_when_its_guard_is_dropped() {
        {
            let _outer = InFile::enter().expect("entered");
            assert!(InFile::enter().is_none(), "nested entry is refused");
        }
        assert!(InFile::enter().is_some(), "left again");
    }
}
