/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:06.215301
+ Revised: 	2026/12/05 21:44:34.946086
*/

//! The cell texts of every table row in an HTML page: just enough HTML for Limitless TCG's set list. Text is
//! unescaped and its whitespace collapsed, as Python's `HTMLParser` with `" ".join(text.split())` gives it; scripts,
//! styles and comments are skipped.

/// Every `<tr>`'s `<td>`/`<th>` texts, in page order.
#[must_use]
pub fn table_rows(html: &str) -> Vec<Vec<String>> {
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut cell: Option<String> = None;
    let mut rest = html;
    while let Some(open) = rest.find('<') {
        if let Some(text) = cell.as_mut() {
            text.push_str(&unescape(&rest[..open]));
        }
        rest = &rest[open..];
        if !rest[1..].starts_with(|c: char| c.is_ascii_alphabetic() || c == '/' || c == '!') {
            // a `<` that starts no tag is text, as for Python's HTMLParser
            if let Some(text) = cell.as_mut() {
                text.push('<');
            }
            rest = &rest[1..];
            continue;
        }
        let (tag, after) = next_tag(rest);
        rest = after;
        match tag {
            Tag::Open(name) if name == "tr" => rows.push(Vec::new()),
            Tag::Open(name) if (name == "td" || name == "th") && !rows.is_empty() => cell = Some(String::new()),
            Tag::Close(name) if name == "td" || name == "th" => {
                if let (Some(text), Some(row)) = (cell.take(), rows.last_mut()) {
                    row.push(text.split_whitespace().collect::<Vec<_>>().join(" "));
                }
            }
            _ => {}
        }
    }
    rows
}

enum Tag {
    Open(String),
    Close(String),
    Other,
}

/// The tag at the start of `html` (which starts with `<`) and the text after it; a script or style is skipped
/// whole, a comment too.
fn next_tag(html: &str) -> (Tag, &str) {
    if let Some(comment) = html.strip_prefix("<!--") {
        return (Tag::Other, comment.find("-->").map_or("", |end| &comment[end + 3..]));
    }
    let (inner, rest) = match tag_close(html) {
        Some(close) => (&html[1..close], &html[close + 1..]),
        None => (&html[1..], ""),
    };
    let (closing, inner) = inner.strip_prefix('/').map_or((false, inner), |i| (true, i));
    let name: String = inner
        .chars()
        .take_while(char::is_ascii_alphanumeric)
        .collect::<String>()
        .to_ascii_lowercase();
    if name.is_empty() {
        return (Tag::Other, rest);
    }
    if !closing && (name == "script" || name == "style") {
        let close = format!("</{name}");
        let skipped = rest.to_ascii_lowercase().find(&close).map_or("", |at| &rest[at..]);
        return (Tag::Other, skipped);
    }
    (if closing { Tag::Close(name) } else { Tag::Open(name) }, rest)
}

/// The index of the `>` closing the tag that starts `html`, quotes respected; `None` for an unclosed tag.
fn tag_close(html: &str) -> Option<usize> {
    let mut quote: Option<char> = None;
    for (i, c) in html.char_indices().skip(1) {
        match (quote, c) {
            (None, '"' | '\'') => quote = Some(c),
            (Some(q), _) if q == c => quote = None,
            (None, '>') => return Some(i),
            _ => {}
        }
    }
    None
}

/// `text` with the character references a set list uses replaced; `&amp;` last, so `&amp;lt;` stays `&lt;`.
fn unescape(text: &str) -> String {
    const NAMED: [(&str, &str); 6] = [
        ("&lt;", "<"),
        ("&gt;", ">"),
        ("&quot;", "\""),
        ("&#39;", "'"),
        ("&nbsp;", "\u{a0}"),
        ("&amp;", "&"),
    ];
    if !text.contains('&') {
        return text.to_owned();
    }
    NAMED
        .iter()
        .fold(text.to_owned(), |out, (from, to)| out.replace(from, to))
}
