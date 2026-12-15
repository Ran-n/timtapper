/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:46.134979
+ Revised: 	2026/12/15 14:06:32.748360
*/

//! The small building blocks screens are made of (`ui/widgets.py`), one file per group. They take their data as
//! props and report presses upwards; none reads the database.

mod badges;
mod brand;
mod leader;
mod pill;
mod surface;

pub use badges::{ChooserBadge, DieBadge, DieFace, ResultBadge, ScoreBadge, TurnBadge, result_color, result_letter};
pub use brand::{Flag, Logo, flag_src};
pub use leader::{ByePortrait, ColorBar, LeaderPortrait, LeaderRow, RowLook, breakable, color_bands, portrait_border};
pub use pill::{EventTypePill, Pill, PillLook, RecordBadges, Weight, event_type_icon, rate_color, tier_color};
pub use surface::{BigNumber, Caption, Card, EmptyState, Pressed, Section, StatTile, activates};
