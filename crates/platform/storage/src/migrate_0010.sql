/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 00:48:51.673069
+ Revised: 	2026/12/23 04:00:46.859567
*/


-- Schema revision 0010, run by `migrate::to_0010` in one transaction. It applies after 0009 and touches only
-- `user_edit` and the revision number, so it does not depend on what 0009 changes.
--
-- user_edit's CHECK learns the match field `opponent_name` (item 47): a name the person typed or edited on a round is
-- theirs, so a refresh from TCG+ never overwrites it. SQLite can't alter a CHECK, so the table is rebuilt; the two
-- deleted-marks triggers refer to it, so they are dropped first and made again after the rename.
DROP TRIGGER IF EXISTS trg_event_deleted_marks;
DROP TRIGGER IF EXISTS trg_match_deleted_marks;

CREATE TABLE user_edit_0010 (
	entity VARCHAR(8) NOT NULL,
	entity_id INTEGER NOT NULL,
	field VARCHAR(16) NOT NULL,
	PRIMARY KEY (entity, entity_id, field),
	CONSTRAINT ck_user_edit_entity CHECK (entity IN ('event', 'match')),
	CONSTRAINT ck_user_edit_field CHECK (
		(entity = 'event' AND field IN ('name', 'event_type', 'date', 'leader', 'notes', 'placement', 'players', 'dropped', 'set', 'finished', 'store'))
		OR (entity = 'match' AND field IN ('kind', 'best_of', 'opponent', 'opponent_name', 'notes',
			'results:1', 'results:2', 'results:3', 'turn_order:1', 'turn_order:2', 'turn_order:3'))
	)
);

INSERT INTO user_edit_0010 (entity, entity_id, field)
    SELECT entity, entity_id, field FROM user_edit;
DROP TABLE user_edit;
ALTER TABLE user_edit_0010 RENAME TO user_edit;

CREATE TRIGGER trg_event_deleted_marks AFTER DELETE ON event
BEGIN DELETE FROM user_edit WHERE entity = 'event' AND entity_id = OLD.id; END;

CREATE TRIGGER trg_match_deleted_marks AFTER DELETE ON "match"
BEGIN DELETE FROM user_edit WHERE entity = 'match' AND entity_id = OLD.id; END;

UPDATE alembic_version SET version_num = '0010';
