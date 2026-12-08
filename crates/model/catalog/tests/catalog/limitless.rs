/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:18.938174
+ Revised: 	2026/12/08 16:14:39.749043
*/

//! Reading set release dates off Limitless TCG's set list.

use proptest::prelude::*;
use timtapper_catalog::limitless::{parse_date, parse_release_dates};

fn row(code: &str, name: &str, day: &str) -> String {
    let link = "/cards/x";
    format!(
        "<tr>\n  <td><a href=\"{link}\">{code}</a></td>\n  <td><a href=\"{link}\">{name}</a></td>\n  <td><a \
         href=\"{link}\">{day}</a></td>\n  <td class=\"md-only\"><a href=\"{link}\">155 <span \
         class=\"playability\">70.32%</span></a></td>\n</tr>\n"
    )
}

/// The page as Limitless TCG lays it out: a heading row, a sub-heading per product line, a row per set.
fn page() -> String {
    format!(
        "<html><head><script>var t = '<tr><td>OP77</td><td>x</td><td>01 Jan 26</td></tr>';</script></head><body>\
         <table><tr><th>Code</th><th>Name</th><th>Release Date</th><th class='md-only'>Cards</th></tr><!-- <tr> \
         --><tr><th class='sub-heading' colspan=6>Booster Packs</th></tr>{}{}{}<tr><th class='sub-heading' \
         colspan=6>Starter Decks</th></tr>{}</table><p>Promotional products are now listed on their own \
         page.</p></body></html>",
        row("OP16", "The Time of Battle", "12 Jun 26"),
        row("EB03", "One Piece Heroines Edition", "20 Feb 26"),
        row("OP01", "Romance Dawn", "02 Dec 22"),
        row("ST36", "YELLOW Eustass&quot;Captain&quot;Kid", "31 Jul 26"),
    )
}

#[test]
fn dates_are_read_in_english_and_only_real_days() {
    let cases = [
        ("12 Jun 26", Some("2026-06-12")),
        ("02 Dec 22", Some("2022-12-02")),
        ("2 Dec 22", Some("2022-12-02")),
        ("29 Feb 28", Some("2028-02-29")),
        ("31 Feb 26", None),
        ("12 Jux 26", None),
        ("12 jun 26", None),
        ("2026-06-12", None),
        ("", None),
    ];
    for (text, day) in cases {
        assert_eq!(parse_date(text).as_deref(), day, "{text:?}");
    }
}

#[test]
fn every_set_row_is_read_and_headings_scripts_and_comments_skipped() {
    let releases = parse_release_dates(&page());
    let got: Vec<(&str, &str)> = releases.iter().map(|(c, d)| (c.as_str(), d.as_str())).collect();
    assert_eq!(
        got,
        [
            ("EB03", "2026-02-20"),
            ("OP01", "2022-12-02"),
            ("OP16", "2026-06-12"),
            ("ST36", "2026-07-31")
        ]
    );
}

#[test]
fn rows_with_unreadable_dates_are_skipped() {
    let html = format!(
        "<table>{}{}</table>",
        row("OP99", "Future", "TBA"),
        row("OP01", "Romance Dawn", "02 Dec 22")
    );
    let releases = parse_release_dates(&html);
    assert_eq!(releases.keys().collect::<Vec<_>>(), ["OP01"]);
}

#[test]
fn a_page_without_sets_gives_nothing() {
    for html in [
        "",
        "<p>maintenance</p>",
        "<table><tr><td>OP01</td><td>short</td></tr></table>",
        "<tr",
        "<",
    ] {
        assert!(parse_release_dates(html).is_empty(), "{html:?}");
    }
}

#[test]
fn cell_text_is_unescaped_once_and_whitespace_collapsed() {
    let rows = timtapper_catalog::table_rows("<tr><td> a\n &amp;lt; b&nbsp;c </td><td x='>'>d</td></tr>");
    assert_eq!(rows, [vec!["a &lt; b c".to_owned(), "d".to_owned()]]);
    let text = timtapper_catalog::table_rows("<tr><td>1 < 2 <= 3</td></tr>");
    assert_eq!(text, [vec!["1 < 2 <= 3".to_owned()]], "a < that starts no tag is text");
}

proptest! {
    #[test]
    fn garbage_never_panics(html in ".{0,200}") {
        let _ = parse_release_dates(&html);
    }

    #[test]
    fn tag_soup_never_panics(parts in prop::collection::vec(prop_oneof![Just("<tr>"), Just("<td>"), Just("</td>"), Just("<th"), Just("<!--"), Just("<script>"), Just("OP01"), Just("12 Jun 26"), Just("'"), Just(">")], 0..20)) {
        let _ = parse_release_dates(&parts.concat());
    }
}

#[test]
fn a_date_cell_has_exactly_a_digit_day_a_month_and_a_two_digit_year() {
    assert_eq!(parse_date("12 Jun 26").as_deref(), Some("2026-06-12"));
    for bad in ["12 Jun 26 extra", "+1 Jun 26", "12 Jun +6", "123 Jun 26"] {
        assert_eq!(parse_date(bad), None, "{bad}");
    }
}

#[test]
fn only_letters_then_digits_make_a_set_code_row() {
    let html = format!(
        "<table>{}{}{}{}</table>",
        row("OP01", "Romance Dawn", "2 Dec 22"),
        row("OP", "No number", "2 Dec 22"),
        row("12", "No letters", "2 Dec 22"),
        row("OP+1", "A sign", "2 Dec 22"),
    );
    let releases = parse_release_dates(&html);
    assert_eq!(releases.keys().map(String::as_str).collect::<Vec<_>>(), ["OP01"]);
}

#[test]
fn header_cells_count_and_tags_inside_a_cell_are_its_text() {
    let rows = timtapper_catalog::table_rows(
        "<table><tr><th>Code</th><td>a <b>bold</b> <i>c</i></td></tr><tr><td>x</td></tr></table>",
    );
    assert_eq!(
        rows,
        [vec!["Code".to_owned(), "a bold c".to_owned()], vec!["x".to_owned()]]
    );
}
