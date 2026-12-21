/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:39:26.265236
+ Revised: 	2026/12/21 14:27:56.726174
*/

-- The Python app's schema at Alembic revision 0006, as its migrations leave it (dumped from a database they
-- built), plus the seeded lookup rows. A fresh Rust install creates this and then upgrades it to 0007 (migrate.rs),
-- exactly as an existing 0006 file is upgraded, so a fresh database and a migrated one are the same.

CREATE TABLE alembic_version (
	version_num VARCHAR(32) NOT NULL, 
	CONSTRAINT alembic_version_pkc PRIMARY KEY (version_num)
);

CREATE TABLE color (
	id INTEGER NOT NULL, 
	name VARCHAR(16) NOT NULL, 
	PRIMARY KEY (id), 
	UNIQUE (name)
);

CREATE TABLE card_set (
	id INTEGER NOT NULL, 
	code VARCHAR(16) NOT NULL, 
	name VARCHAR(120), release_date DATE, 
	PRIMARY KEY (id), 
	UNIQUE (code)
);

CREATE TABLE leader (
	id INTEGER NOT NULL, 
	code VARCHAR(24) NOT NULL, 
	name VARCHAR(120) NOT NULL, 
	set_id INTEGER, 
	PRIMARY KEY (id), 
	UNIQUE (code), 
	FOREIGN KEY(set_id) REFERENCES card_set (id)
);

CREATE TABLE leader_color (
	leader_id INTEGER NOT NULL, 
	color_id INTEGER NOT NULL, 
	PRIMARY KEY (leader_id, color_id), 
	FOREIGN KEY(leader_id) REFERENCES leader (id) ON DELETE CASCADE, 
	FOREIGN KEY(color_id) REFERENCES color (id)
);

CREATE TABLE event_type (
	id INTEGER NOT NULL, 
	"key" VARCHAR(24) NOT NULL, 
	PRIMARY KEY (id), 
	UNIQUE ("key")
);

CREATE TABLE game (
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
	FOREIGN KEY(match_id) REFERENCES "match" (id) ON DELETE CASCADE
);

CREATE TABLE "match" (
	id INTEGER NOT NULL, 
	event_id INTEGER NOT NULL, 
	round_no INTEGER NOT NULL, 
	opponent_leader_id INTEGER, 
	notes TEXT DEFAULT ('') NOT NULL, 
	kind VARCHAR(8) DEFAULT 'swiss' NOT NULL, 
	best_of INTEGER DEFAULT '1' NOT NULL, 
	PRIMARY KEY (id), 
	CONSTRAINT ck_match_round_no CHECK (round_no >= 1), 
	CONSTRAINT uq_match_event_round UNIQUE (event_id, round_no), 
	CONSTRAINT ck_match_best_of CHECK (best_of IN (1, 3)), 
	CONSTRAINT ck_match_kind CHECK (kind IN ('swiss', 'top_cut', 'bye')), 
	CONSTRAINT ck_match_bye_has_no_opponent CHECK ((kind = 'bye') = (opponent_leader_id IS NULL)), 
	FOREIGN KEY(opponent_leader_id) REFERENCES leader (id), 
	FOREIGN KEY(event_id) REFERENCES event (id) ON DELETE CASCADE
);

CREATE INDEX ix_match_opponent_leader_id ON "match" (opponent_leader_id);

CREATE TABLE "event" (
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
	PRIMARY KEY (id), 
	CONSTRAINT ck_event_players CHECK (players IS NULL OR players >= 1), 
	CONSTRAINT ck_event_place_in_field CHECK (placement IS NULL OR players IS NULL OR placement <= players), 
	CONSTRAINT ck_event_placement CHECK (placement IS NULL OR placement >= 1), 
	CONSTRAINT fk_event_set FOREIGN KEY(set_id) REFERENCES card_set (id), 
	FOREIGN KEY(event_type_id) REFERENCES event_type (id), 
	FOREIGN KEY(leader_id) REFERENCES leader (id)
);

CREATE INDEX ix_event_date ON event (date);

INSERT INTO alembic_version (version_num) VALUES ('0006');
INSERT INTO color (id, name) VALUES (1, 'Red');
INSERT INTO color (id, name) VALUES (2, 'Green');
INSERT INTO color (id, name) VALUES (3, 'Blue');
INSERT INTO color (id, name) VALUES (4, 'Purple');
INSERT INTO color (id, name) VALUES (5, 'Black');
INSERT INTO color (id, name) VALUES (6, 'Yellow');
INSERT INTO event_type (id, "key") VALUES (1, 'testing');
INSERT INTO event_type (id, "key") VALUES (2, 'locals');
INSERT INTO event_type (id, "key") VALUES (3, 'regional');
INSERT INTO event_type (id, "key") VALUES (4, 'national');
INSERT INTO event_type (id, "key") VALUES (6, 'other');
INSERT INTO event_type (id, "key") VALUES (7, 'pirates_party');
INSERT INTO event_type (id, "key") VALUES (8, 'release');
INSERT INTO event_type (id, "key") VALUES (9, 'sealed');
INSERT INTO event_type (id, "key") VALUES (10, 'heroines_battle');
INSERT INTO event_type (id, "key") VALUES (11, 'team');
INSERT INTO event_type (id, "key") VALUES (12, 'store_championship');
INSERT INTO event_type (id, "key") VALUES (13, 'treasure_cup');
INSERT INTO event_type (id, "key") VALUES (14, 'flagship');
INSERT INTO event_type (id, "key") VALUES (15, 'extra_battle');
INSERT INTO event_type (id, "key") VALUES (16, 'worlds');
