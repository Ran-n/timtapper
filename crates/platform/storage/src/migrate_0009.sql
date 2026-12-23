/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 00:09:26.837500
+ Revised: 	2026/12/23 00:09:26.837500
*/

-- Schema revision 0009, run by `migrate::to_0009` in one transaction.
--
-- The kept TCG+ list (item 35): a cache of TCG+'s own list of the player's events, shown at once when the screen
-- opens and refreshed behind it. The rows are TCG+'s answers, not the person's data: a tab is replaced whole on each
-- refresh, the backup never carries them, and signing out clears them. `tab` is TCG+'s `selected_tab` (1 entered,
-- 3 past events); `position` is the order on screen (0 first).
CREATE TABLE tcg_plus_listing (
	tab INTEGER NOT NULL CHECK (tab IN (1, 3)),
	tcg_id INTEGER NOT NULL,
	position INTEGER NOT NULL CHECK (position >= 0),
	series_title TEXT CHECK (length(series_title) <= 300),
	organiser TEXT CHECK (length(organiser) <= 300),
	start TEXT CHECK (length(start) <= 64),
	PRIMARY KEY (tab, tcg_id),
	UNIQUE (tab, position)
);

-- What TCG+ said about each tab when it was last read: its total (NULL when TCG+ didn't say, so paging can't go on)
-- and when that read was made (the local time, `YYYY-MM-DD HH:MM`). One row per tab, so the tab's facts depend on
-- nothing but the tab.
CREATE TABLE tcg_plus_listing_tab (
	tab INTEGER NOT NULL PRIMARY KEY CHECK (tab IN (1, 3)),
	total INTEGER CHECK (total IS NULL OR total >= 0),
	refreshed_at TEXT NOT NULL CHECK (length(refreshed_at) <= 64)
);

UPDATE alembic_version SET version_num = '0009';
