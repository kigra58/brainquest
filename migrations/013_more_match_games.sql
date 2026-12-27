-- The game list now lives in code, so the column constraint goes. SQLite cannot drop one in
-- place, and dropping `matches` would cascade, so all three tables are copied and rebuilt.
CREATE TABLE copy_matches AS SELECT * FROM matches;
CREATE TABLE copy_players AS SELECT * FROM match_players;
CREATE TABLE copy_chat AS SELECT * FROM chat_messages;
DROP TRIGGER close_matches_of_deleted_user;
DROP TABLE chat_messages;
DROP TABLE match_players;
DROP TABLE matches;

CREATE TABLE matches (
    id TEXT PRIMARY KEY,
    code TEXT NOT NULL UNIQUE,
    game TEXT NOT NULL,
    seats INTEGER NOT NULL CHECK (seats BETWEEN 2 AND 4),
    private INTEGER NOT NULL DEFAULT 0 CHECK (private IN (0, 1)),
    status TEXT NOT NULL DEFAULT 'waiting' CHECK (status IN ('waiting', 'active', 'done')),
    state TEXT NOT NULL DEFAULT 'null',
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE INDEX idx_matches_open ON matches(status, private, game, created_at);
CREATE TABLE match_players (
    match_id TEXT NOT NULL REFERENCES matches(id) ON DELETE CASCADE,
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    seat INTEGER NOT NULL,
    PRIMARY KEY (match_id, user_id),
    UNIQUE (match_id, seat)
);
CREATE INDEX idx_match_players_user ON match_players(user_id);
CREATE TABLE chat_messages (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    match_id TEXT REFERENCES matches(id) ON DELETE CASCADE,
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    body TEXT NOT NULL CHECK (length(body) BETWEEN 1 AND 500),
    created_at TEXT NOT NULL
);
CREATE INDEX idx_chat_room ON chat_messages(match_id, id);

INSERT INTO matches SELECT * FROM copy_matches;
INSERT INTO match_players SELECT * FROM copy_players;
INSERT INTO chat_messages SELECT * FROM copy_chat;
DROP TABLE copy_matches;
DROP TABLE copy_players;
DROP TABLE copy_chat;

CREATE TRIGGER close_matches_of_deleted_user BEFORE DELETE ON users
BEGIN
    UPDATE matches SET status = 'done'
    WHERE id IN (SELECT match_id FROM match_players WHERE user_id = OLD.id);
END;
