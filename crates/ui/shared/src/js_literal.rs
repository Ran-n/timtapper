/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 20:00:00.000000
+ Revised: 	2026/12/15 21:09:46.547269
*/

//! Text handed to the page's script (`document::eval`) as a JavaScript string literal. Every value a page script takes
//! from Rust goes through [`js_string`], constants included (an id, a class, a selector), so the escaping is written
//! once and no value can end the script's string. A number is the one exception: Rust formats its digits itself.

use dioxus::prelude::document;

/// `text` as a double-quoted JavaScript string literal. Only ASCII letters, digits and spaces stay as they are; every
/// other UTF-16 unit becomes a `\uXXXX` escape, so no quote, backslash or line break can end the literal, and any text
/// reaches the page exactly as it was given.
#[must_use]
pub fn js_string(text: &str) -> String {
    let body: String = text
        .encode_utf16()
        .map(|unit| match u8::try_from(unit) {
            Ok(b) if b.is_ascii_alphanumeric() || b == b' ' => char::from(b).to_string(),
            _ => format!("\\u{unit:04x}"),
        })
        .collect();
    format!("\"{body}\"")
}

/// The page script that sets the value of the input or text area inside `scope` (a CSS selector) to `text`; nothing
/// happens when the scope has no such field.
#[must_use]
pub fn set_field_script(scope: &str, text: &str) -> String {
    let query = js_string(&format!("{scope} input, {scope} textarea"));
    let value = js_string(text);
    format!("const field = document.querySelector({query}); if (field) field.value = {value};")
}

/// Shows `text` in the input (or text area) inside `scope` again, in place: the field is not redrawn, so the focus
/// stays where the person has it.
pub fn show_text_in_field(scope: &str, text: &str) {
    document::eval(&set_field_script(scope, text));
}

#[cfg(test)]
mod tests {
    use super::{js_string, set_field_script};

    #[test]
    fn the_script_selects_the_scope_s_input_or_text_area() {
        let script = set_field_script("[data-testid=\"sim-players\"]", "4");
        let query = js_string("[data-testid=\"sim-players\"] input, [data-testid=\"sim-players\"] textarea");
        assert!(script.contains(&format!("querySelector({query})")), "{script}");
        assert!(script.ends_with("field.value = \"4\";"), "{script}");
    }

    #[test]
    fn a_text_cannot_end_the_script() {
        assert!(!set_field_script("x", "1\"); alert(1); \"").contains("alert(1);\""));
    }

    #[test]
    fn a_path_is_quoted_with_its_separators_escaped() {
        assert_eq!(js_string("/event/12"), "\"\\u002fevent\\u002f12\"");
    }

    #[test]
    fn quotes_backslashes_and_breaks_cannot_end_the_literal() {
        assert_eq!(js_string("a'\"\\\n"), "\"a\\u0027\\u0022\\u005c\\u000a\"");
    }

    #[test]
    fn a_non_ascii_text_is_escaped_by_utf16_unit() {
        assert_eq!(js_string("é😀"), "\"\\u00e9\\ud83d\\ude00\"");
    }

    #[test]
    fn spaces_and_letters_stay_as_they_are() {
        assert_eq!(js_string("Round 3"), "\"Round 3\"");
    }
}
