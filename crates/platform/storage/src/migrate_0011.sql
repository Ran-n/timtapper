/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 04:00:00.000000
+ Revised: 	2026/12/23 04:00:00.000000
*/

-- Schema revision 0011, run by `migrate::to_0011` in one transaction.
--
-- Note: this revision was numbered 0011 while item 47's 0010 was not yet in main. If 0010 lands first, the chain
-- becomes 0010 -> 0011 (rename the file's number and `to_0011`'s upgrade from 0010 in `migrate.rs`).
--
-- The place of each store, as TCG+ gives it (the Upcoming search's centre, item 55). One row per store name, the name
-- being the organiser's text as the import stores it in `event.store`. Coordinates are TCG+'s own (latitude and
-- longitude); a place is refreshed whenever an import or refresh of an event at that store gives one. Nothing here is
-- the person's data: no backup carries it, and signing out keeps nothing of it either (it's TCG+'s public place).
CREATE TABLE store_place (
	store TEXT NOT NULL PRIMARY KEY CHECK (store <> ''),
	lat REAL NOT NULL CHECK (lat BETWEEN -90 AND 90),
	lng REAL NOT NULL CHECK (lng BETWEEN -180 AND 180),
	last_seen TEXT NOT NULL CHECK (length(last_seen) <= 64)
);

UPDATE alembic_version SET version_num = '0011';
