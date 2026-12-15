/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 15:46:42.877100
+ Revised: 	2026/12/15 15:46:42.877100
*/

//! The text of a panic, for the log: work that panicked says so in the log instead of ending with nothing.

use std::any::Any;

/// The message of a panic's payload: the text of a `&str` or a `String`, as `panic!` makes them.
#[must_use]
pub fn panic_text(payload: &(dyn Any + Send)) -> &str {
    payload
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("no message")
}

#[cfg(test)]
mod tests {
    use super::panic_text;

    #[test]
    fn a_panic_message_is_read_whatever_its_payload_type() {
        let text: Box<dyn std::any::Any + Send> = Box::new("a fixed message");
        let owned: Box<dyn std::any::Any + Send> = Box::new(String::from("a formatted message"));
        let other: Box<dyn std::any::Any + Send> = Box::new(7u8);
        assert_eq!(panic_text(text.as_ref()), "a fixed message");
        assert_eq!(panic_text(owned.as_ref()), "a formatted message");
        assert_eq!(panic_text(other.as_ref()), "no message");
    }
}
