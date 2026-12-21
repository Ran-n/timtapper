/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:27:41.238849
+ Revised: 	2026/12/21 14:27:41.238849
*/

-- Revision 0006 -> 0007, run in one transaction by migrate.rs with foreign keys off (a DROP TABLE of a parent would
-- otherwise cascade into its children). Each table with a new rule is copied into a table that has it, the old one
-- dropped and the new one renamed: every existing row is copied with its id, and a row that breaks a new rule makes
-- the copy fail, which rolls the whole upgrade back (the file stays at 0006). The indexes go with their tables, so
-- they are made again. Triggers come last, after the copies, so the copies never meet them.

CREATE TABLE new_card_set (
	id INTEGER NOT NULL,
	code VARCHAR(16) NOT NULL,
	name VARCHAR(120),
	release_date DATE,
	PRIMARY KEY (id),
	UNIQUE (code),
	CONSTRAINT ck_card_set_code_length CHECK (length(code) <= 16)
);
INSERT INTO new_card_set (id, code, name, release_date) SELECT id, code, name, release_date FROM card_set;
DROP TABLE card_set;
ALTER TABLE new_card_set RENAME TO card_set;

CREATE TABLE new_leader (
	id INTEGER NOT NULL,
	code VARCHAR(24) NOT NULL,
	name VARCHAR(120) NOT NULL,
	set_id INTEGER,
	PRIMARY KEY (id),
	UNIQUE (code),
	CONSTRAINT ck_leader_code_length CHECK (length(code) <= 24),
	FOREIGN KEY(set_id) REFERENCES card_set (id)
);
INSERT INTO new_leader (id, code, name, set_id) SELECT id, code, name, set_id FROM leader;
DROP TABLE leader;
ALTER TABLE new_leader RENAME TO leader;

CREATE TABLE new_event (
	id INTEGER NOT NULL,
	name VARCHAR(120) NOT NULL,
	event_type_id INTEGER NOT NULL,
	date DATE NOT NULL,
	leader_id INTEGER,
	notes TEXT DEFAULT ('') NOT NULL,
	created_at DATETIME DEFAULT (CURRENT_TIMESTAMP) NOT NULL,
	placement INTEGER,
	players INTEGER,
	dropped BOOLEAN DEFAULT 0 NOT NULL,
	set_id INTEGER,
	source VARCHAR(8) DEFAULT 'manual' NOT NULL,
	tcg_plus_event_id INTEGER,
	refreshed_at DATETIME,
	PRIMARY KEY (id),
	CONSTRAINT ck_event_players CHECK (players IS NULL OR players >= 1),
	CONSTRAINT ck_event_place_in_field CHECK (placement IS NULL OR players IS NULL OR placement <= players),
	CONSTRAINT ck_event_placement CHECK (placement IS NULL OR placement >= 1),
	CONSTRAINT ck_event_name_length CHECK (length(name) <= 120),
	CONSTRAINT ck_event_date CHECK (date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
	CONSTRAINT ck_event_dropped CHECK (dropped IN (0, 1)),
	CONSTRAINT ck_event_source CHECK (source IN ('manual', 'tcg_plus')),
	CONSTRAINT ck_event_tcg_plus_id CHECK (source = 'manual' OR tcg_plus_event_id IS NOT NULL),
	CONSTRAINT uq_event_tcg_plus_id UNIQUE (tcg_plus_event_id),
	CONSTRAINT fk_event_set FOREIGN KEY(set_id) REFERENCES card_set (id),
	FOREIGN KEY(event_type_id) REFERENCES event_type (id),
	FOREIGN KEY(leader_id) REFERENCES leader (id)
);
INSERT INTO new_event (id, name, event_type_id, date, leader_id, notes, created_at, placement, players, dropped, set_id)
	SELECT id, name, event_type_id, date, leader_id, notes, created_at, placement, players, dropped, set_id FROM event;
DROP TABLE event;
ALTER TABLE new_event RENAME TO event;
CREATE INDEX ix_event_date ON event (date);

CREATE TABLE new_match (
	id INTEGER NOT NULL,
	event_id INTEGER NOT NULL,
	round_no INTEGER NOT NULL,
	opponent_leader_id INTEGER,
	notes TEXT DEFAULT ('') NOT NULL,
	kind VARCHAR(8) DEFAULT 'swiss' NOT NULL,
	best_of INTEGER DEFAULT '1' NOT NULL,
	source VARCHAR(8) DEFAULT 'manual' NOT NULL,
	table_no TEXT,
	opponent_name TEXT,
	opponent_member TEXT,
	PRIMARY KEY (id),
	CONSTRAINT ck_match_round_no CHECK (round_no >= 1),
	CONSTRAINT uq_match_event_round UNIQUE (event_id, round_no),
	CONSTRAINT ck_match_best_of CHECK (best_of IN (1, 3)),
	CONSTRAINT ck_match_kind CHECK (kind IN ('swiss', 'top_cut', 'bye')),
	CONSTRAINT ck_match_bye_has_no_opponent CHECK (kind <> 'bye' OR opponent_leader_id IS NULL),
	CONSTRAINT ck_match_source CHECK (source IN ('manual', 'tcg_plus')),
	FOREIGN KEY(opponent_leader_id) REFERENCES leader (id),
	FOREIGN KEY(event_id) REFERENCES event (id) ON DELETE CASCADE
);
INSERT INTO new_match (id, event_id, round_no, opponent_leader_id, notes, kind, best_of)
	SELECT id, event_id, round_no, opponent_leader_id, notes, kind, best_of FROM "match";
DROP TABLE "match";
ALTER TABLE new_match RENAME TO "match";
CREATE INDEX ix_match_opponent_leader_id ON "match" (opponent_leader_id);

CREATE TABLE new_game (
	id INTEGER NOT NULL,
	match_id INTEGER NOT NULL,
	game_no INTEGER NOT NULL,
	result VARCHAR(1),
	went_first BOOLEAN,
	chose_turn BOOLEAN,
	PRIMARY KEY (id),
	CONSTRAINT uq_game_match_no UNIQUE (match_id, game_no),
	CONSTRAINT ck_game_no CHECK (game_no BETWEEN 1 AND 3),
	CONSTRAINT ck_game_result CHECK (result IN ('W', 'L')),
	CONSTRAINT ck_game_went_first CHECK (went_first IN (0, 1)),
	CONSTRAINT ck_game_chose_turn CHECK (chose_turn IN (0, 1)),
	FOREIGN KEY(match_id) REFERENCES "match" (id) ON DELETE CASCADE
);
INSERT INTO new_game (id, match_id, game_no, result, went_first, chose_turn)
	SELECT id, match_id, game_no, result, went_first, chose_turn FROM game;
DROP TABLE game;
ALTER TABLE new_game RENAME TO game;

CREATE TABLE user_edit (
	entity VARCHAR(8) NOT NULL,
	entity_id INTEGER NOT NULL,
	field VARCHAR(16) NOT NULL,
	PRIMARY KEY (entity, entity_id, field),
	CONSTRAINT ck_user_edit_entity CHECK (entity IN ('event', 'match')),
	CONSTRAINT ck_user_edit_field CHECK (
		(entity = 'event' AND field IN ('name', 'event_type', 'date', 'leader', 'notes', 'placement', 'players', 'dropped', 'set'))
		OR (entity = 'match' AND field IN ('kind', 'best_of', 'opponent', 'notes', 'games'))
	)
);

CREATE TABLE standing (
	event_id INTEGER NOT NULL,
	round_no INTEGER NOT NULL,
	position INTEGER NOT NULL,
	rank INTEGER NOT NULL,
	player_name TEXT NOT NULL,
	member TEXT,
	wins INTEGER NOT NULL,
	losses INTEGER NOT NULL,
	draws INTEGER NOT NULL,
	points INTEGER NOT NULL,
	omw REAL,
	ogw REAL,
	oomw REAL,
	is_self BOOLEAN NOT NULL,
	PRIMARY KEY (event_id, round_no, position),
	CONSTRAINT ck_standing_round_no CHECK (round_no >= 1),
	CONSTRAINT ck_standing_position CHECK (position >= 1),
	CONSTRAINT ck_standing_rank CHECK (rank >= 1),
	CONSTRAINT ck_standing_counts CHECK (wins >= 0 AND losses >= 0 AND draws >= 0 AND points >= 0),
	CONSTRAINT ck_standing_is_self CHECK (is_self IN (0, 1)),
	CONSTRAINT ck_standing_name_length CHECK (length(player_name) <= 120),
	FOREIGN KEY(event_id) REFERENCES event (id) ON DELETE CASCADE
);

UPDATE alembic_version SET version_num = '0007';
