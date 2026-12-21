/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:55:00.000000
+ Revised: 	2026/12/21 16:55:00.000000
*/

//! Which rows of a standings table the screen draws: the top rows and the person's own row with the rows either side
//! of it, the rest folded into one gap line. A table of 1280 players is drawn as a few dozen rows, not 1280; "show all"
//! draws every row. Pure: the screen only maps the slots to rows.

/// The rows at the top of the table always drawn.
pub const TOP: usize = 10;

/// The rows either side of the person's own row drawn.
pub const AROUND: usize = 3;

/// One line of the window: a row of the table (its index), or a gap of rows not drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot {
    /// The row at this index of the table.
    Row(usize),
    /// This many rows of the table not drawn, in a run.
    Gap(usize),
}

/// Which rows the window draws: the top rows and the own row's neighbourhood, or every row ("show all").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Span {
    /// The window around the own row and the top.
    Window,
    /// Every row.
    All,
}

/// The slots for a table of `len` rows whose own row is at `own` (if any): every row for `Span::All`, else the top rows
/// and the own row's neighbourhood, with each run of rows left out folded into a gap.
#[must_use]
pub fn window(len: usize, own: Option<usize>, span: Span) -> Vec<Slot> {
    let mut slots = Vec::new();
    let mut hidden = 0;
    for index in 0..len {
        if span == Span::All || shown(index, len, own) {
            if hidden > 0 {
                slots.push(Slot::Gap(hidden));
                hidden = 0;
            }
            slots.push(Slot::Row(index));
        } else {
            hidden += 1;
        }
    }
    if hidden > 0 {
        slots.push(Slot::Gap(hidden));
    }
    slots
}

/// Whether row `index` of `len` is drawn without "show all": in the top rows, or within [`AROUND`] of the own row.
fn shown(index: usize, len: usize, own: Option<usize>) -> bool {
    index < TOP.min(len) || own.is_some_and(|mine| index.abs_diff(mine) <= AROUND)
}

/// How many rows the window draws without "show all" (for the tests and the timing).
#[must_use]
pub fn drawn(len: usize, own: Option<usize>) -> usize {
    window(len, own, Span::Window)
        .iter()
        .map(|slot| match slot {
            Slot::Row(_) => 1,
            Slot::Gap(_) => 0,
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::{Slot, Span, drawn, window};

    #[test]
    fn a_short_table_is_all_rows_with_no_gap() {
        let slots = window(5, Some(2), Span::Window);
        assert_eq!(slots, (0..5).map(Slot::Row).collect::<Vec<_>>());
    }

    #[test]
    fn the_top_and_the_own_row_with_its_neighbours_are_drawn_and_the_rest_is_one_gap() {
        let slots = window(40, Some(20), Span::Window);
        assert_eq!(slots.first(), Some(&Slot::Row(0)));
        assert!(slots.contains(&Slot::Row(20)));
        assert!(slots.contains(&Slot::Row(17)) && slots.contains(&Slot::Row(23)));
        assert!(!slots.contains(&Slot::Row(16)) && !slots.contains(&Slot::Row(24)));
        let gaps = slots.iter().filter(|s| matches!(s, Slot::Gap(_))).count();
        assert_eq!(gaps, 2, "{slots:?}");
    }

    #[test]
    fn a_table_of_1280_players_draws_a_few_dozen_rows_and_show_all_draws_them_all() {
        assert!(drawn(1280, Some(900)) <= 2 * super::AROUND + super::TOP + 1);
        assert_eq!(drawn(1280, None), super::TOP);
        let all = window(1280, Some(900), Span::All);
        assert_eq!(all.len(), 1280);
    }

    #[test]
    fn every_row_is_drawn_or_counted_in_a_gap_exactly_once() {
        for own in [None, Some(0), Some(7), Some(1279)] {
            let slots = window(1280, own, Span::Window);
            let total: usize = slots
                .iter()
                .map(|s| match s {
                    Slot::Row(_) => 1,
                    Slot::Gap(n) => *n,
                })
                .sum();
            assert_eq!(total, 1280, "{own:?}");
        }
    }
}
