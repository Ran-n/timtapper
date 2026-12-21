/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:48:25.130900
+ Revised: 	2026/12/21 14:20:44.952882
*/

//! The Swiss rounds and the top cut the rules give a field of a given size (the Bandai Tournament Rules Manual,
//! October 2025). An event page can say otherwise (a Store Championship has no cut; a 1 280-player Regional ran 10
//! rounds), so the table is the default the caller can override.

/// The Swiss rounds and the top cut (`None`: no cut) of a field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Format {
    /// Swiss rounds.
    pub rounds: usize,
    /// Players who make the top cut; `None` when there is none.
    pub cut: Option<u32>,
}

/// The rules' rows: the most players of the row, and its format.
const ROWS: [(u32, Format); 9] = [
    (8, Format { rounds: 3, cut: None }),
    (
        16,
        Format {
            rounds: 4,
            cut: Some(2),
        },
    ),
    (
        32,
        Format {
            rounds: 5,
            cut: Some(4),
        },
    ),
    (
        64,
        Format {
            rounds: 6,
            cut: Some(8),
        },
    ),
    (
        128,
        Format {
            rounds: 7,
            cut: Some(8),
        },
    ),
    (
        256,
        Format {
            rounds: 8,
            cut: Some(16),
        },
    ),
    (
        512,
        Format {
            rounds: 9,
            cut: Some(16),
        },
    ),
    (
        1024,
        Format {
            rounds: 10,
            cut: Some(32),
        },
    ),
    (
        2048,
        Format {
            rounds: 11,
            cut: Some(32),
        },
    ),
];

/// The default format of a field of `players`; `None` for fewer than 4 (no event) or more than 2048 (not in the
/// rules' table).
#[must_use]
pub fn format_for(players: u32) -> Option<Format> {
    if players < 4 {
        return None;
    }
    ROWS.iter()
        .find(|(most, _)| players <= *most)
        .map(|(_, format)| *format)
}

#[cfg(test)]
mod tests {
    use super::{Format, format_for};

    fn fmt(rounds: usize, cut: Option<u32>) -> Format {
        Format { rounds, cut }
    }

    #[test]
    fn the_small_rows() {
        assert_eq!(format_for(4), Some(fmt(3, None)));
        assert_eq!(format_for(8), Some(fmt(3, None)));
        assert_eq!(format_for(9), Some(fmt(4, Some(2))));
        assert_eq!(format_for(16), Some(fmt(4, Some(2))));
    }

    #[test]
    fn the_large_rows_at_their_edges() {
        assert_eq!(format_for(33), Some(fmt(6, Some(8))));
        assert_eq!(format_for(64), Some(fmt(6, Some(8))));
        assert_eq!(format_for(65), Some(fmt(7, Some(8))));
        assert_eq!(format_for(1025), Some(fmt(11, Some(32))));
        assert_eq!(format_for(2048), Some(fmt(11, Some(32))));
    }

    #[test]
    fn no_format_outside_the_table() {
        assert_eq!(format_for(3), None);
        assert_eq!(format_for(2049), None);
    }
}
