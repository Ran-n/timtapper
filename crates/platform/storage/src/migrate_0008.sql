/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 17:01:36.044990
+ Revised: 	2026/12/22 17:01:36.044990
*/

-- Schema revision 0008, run by `migrate::to_0008` in one transaction. Built up item by item; nothing is released
-- between the items, so one revision holds them all.
--
-- An event's finished state (item 39). Past events get finished from the day rule in migrate.rs (it passes today's
-- date); an event dated today or later stays in progress.
ALTER TABLE event ADD COLUMN finished INTEGER NOT NULL DEFAULT 0 CHECK (finished IN (0, 1));

-- user_edit's CHECK learns the event field `finished`. SQLite can't alter a CHECK, so the table is rebuilt; the
-- two deleted-marks triggers refer to it, so they are dropped first and made again after the rename.
DROP TRIGGER IF EXISTS trg_event_deleted_marks;
DROP TRIGGER IF EXISTS trg_match_deleted_marks;

CREATE TABLE user_edit_0008 (
	entity VARCHAR(8) NOT NULL,
	entity_id INTEGER NOT NULL,
	field VARCHAR(16) NOT NULL,
	PRIMARY KEY (entity, entity_id, field),
	CONSTRAINT ck_user_edit_entity CHECK (entity IN ('event', 'match')),
	CONSTRAINT ck_user_edit_field CHECK (
		(entity = 'event' AND field IN ('name', 'event_type', 'date', 'leader', 'notes', 'placement', 'players', 'dropped', 'set', 'finished'))
		OR (entity = 'match' AND field IN ('kind', 'best_of', 'opponent', 'notes', 'games'))
	)
);

INSERT INTO user_edit_0008 (entity, entity_id, field) SELECT entity, entity_id, field FROM user_edit;
DROP TABLE user_edit;
ALTER TABLE user_edit_0008 RENAME TO user_edit;

CREATE TRIGGER trg_event_deleted_marks AFTER DELETE ON event
BEGIN DELETE FROM user_edit WHERE entity = 'event' AND entity_id = OLD.id; END;

CREATE TRIGGER trg_match_deleted_marks AFTER DELETE ON "match"
BEGIN DELETE FROM user_edit WHERE entity = 'match' AND entity_id = OLD.id; END;

UPDATE alembic_version SET version_num = '0008';
