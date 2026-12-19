/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/16 09:00:00.000000
+ Revised: 	2026/12/19 23:22:43.794522
*/

//! Folding text for search and for file names: lowercase, without accents, so "Dvořák", "dvorak" and "DVORAK" meet and
//! "İzmir" is found by "izmir". Used by the Stats filters and by the names of shared files.

/// The letters each folded spelling stands for: the spelling, then the characters it folds from. Covers the Latin
/// letters with accents in Latin-1, Latin Extended-A and -B and the Latin Extended Additional block (Vietnamese
/// included), and the letters that have no accent of their own (æ, ø, ł, đ, ß, þ and the digraphs).
const FOLDS: &[(&str, &str)] = &[
    ("a", "àáâãäåāăąǎǟǡǻȁȃȧẚạảấầẩẫậắằẳẵặḁ"),
    ("ae", "æǽǣ"),
    ("b", "ƀƃƅḃḅḇ"),
    ("c", "çćĉċčƈḉȼ"),
    ("d", "ðďđƌƍȡḋḍḏḑḓẟ"),
    ("db", "ȸ"),
    ("dz", "ǆǳ"),
    ("e", "èéêëēĕėęěȅȇȩǝɇẹẻẽếềểễệḕḗḙḛḝ"),
    ("f", "ƒḟ"),
    ("g", "ĝğġģǥǧǵḡ"),
    ("h", "ĥħȟḣḥḧḩḫẖ"),
    ("hv", "ƕ"),
    ("i", "ìíîïĩīĭįıǐȉȋḭḯỉị"),
    ("ij", "ĳ"),
    ("j", "ĵǰȷɉ"),
    ("k", "ķƙǩḱḳḵĸ"),
    ("l", "ĺļľŀłƚƛȴḷḹḻḽ"),
    ("ll", "ỻ"),
    ("lj", "ǉ"),
    ("m", "ḿṁṃ"),
    ("n", "ñńņňŉŋǹṅṇṉṋƞȵ"),
    ("nj", "ǌ"),
    ("o", "òóôõöøōŏőơǒǫǭȍȏȫȭȯȱọỏốồổỗộớờởỡợǿṍṏṑṓ"),
    ("oe", "œ"),
    ("oi", "ƣ"),
    ("ou", "ȣ"),
    ("p", "ƥṕṗ"),
    ("q", "ɋɂ"),
    ("qp", "ȹ"),
    ("r", "ŕŗřȑȓṙṛṝṟɍ"),
    ("s", "śŝşšșṡṣṥṧṩſƨẛẜẝƪƽȿ"),
    ("ss", "ß"),
    ("t", "ţťŧțƫƭṫṭṯṱẗȶ"),
    ("th", "þ"),
    ("ts", "ƾ"),
    ("u", "ùúûüũūŭůűųưǔǖǘǚǜȕȗṳṵṷṹṻụủứừửữự"),
    ("v", "ṽṿỽ"),
    ("w", "ŵẁẃẅẇẉẘƿ"),
    ("x", "ẋẍ"),
    ("y", "ýÿŷƴȳẏẙỳỵỷỹɏỿȝ"),
    ("z", "źżžƶẑẓẕƹƺǯȥɀ"),
];

/// `text` folded: lowercase, the combining marks of accents dropped, each accented or spelt-out letter replaced by
/// its plain letters. Every other character (a digit, a space, a letter from another script) stays as it is.
#[must_use]
pub fn fold(text: &str) -> String {
    let mut folded = String::with_capacity(text.len());
    for c in text.chars().flat_map(char::to_lowercase) {
        if !is_combining_mark(c) {
            push_folded(&mut folded, c);
        }
    }
    folded
}

/// Whether `c` is a combining mark (the accent of a decomposed letter, such as the dot an "İ" lowercases to).
const fn is_combining_mark(c: char) -> bool {
    matches!(c, '\u{300}'..='\u{36f}')
}

/// Appends the plain letters for `c`, or `c` itself when no row of [`FOLDS`] has it.
fn push_folded(out: &mut String, c: char) {
    match FOLDS.iter().find(|(_, from)| from.contains(c)) {
        Some((letters, _)) => out.push_str(letters),
        None => out.push(c),
    }
}

#[cfg(test)]
mod tests {
    use super::fold;

    #[test]
    fn accents_and_marks_are_folded_away() {
        assert_eq!(fold("Dvořák"), "dvorak");
        assert_eq!(fold("Sábado"), "sabado");
        assert_eq!(fold("Şanlıurfa"), "sanliurfa");
        assert_eq!(fold("Ľubomír Ĺdz Ŕ Ģ"), "lubomir ldz r g");
    }

    #[test]
    fn vietnamese_vowels_fold_to_their_letters() {
        assert_eq!(fold("Nguyễn Thị Hồng Đức"), "nguyen thi hong duc");
        assert_eq!(fold("Được Ưu Ơn"), "duoc uu on");
    }

    #[test]
    fn a_dotted_capital_i_folds_to_i() {
        assert_eq!(fold("İzmir"), "izmir");
    }

    #[test]
    fn spelt_out_letters_and_other_scripts() {
        assert_eq!(fold("Straße Æther Œuvre Þor"), "strasse aether oeuvre thor");
        assert_eq!(fold("東 OP-01 7"), "東 op-01 7");
    }

    #[test]
    fn every_lowercase_latin_letter_of_the_blocks_folds_to_ascii() {
        for c in ('\u{c0}'..='\u{24f}').chain('\u{1e00}'..='\u{1eff}') {
            if c.is_alphabetic() && c.is_lowercase() {
                let folded = fold(&c.to_string());
                assert!(
                    folded.chars().all(|f| f.is_ascii_lowercase()),
                    "{c} ({:04X}) folds to {folded:?}",
                    c as u32
                );
            }
        }
    }
}
