CREATE TABLE game_sessions (
    id TEXT PRIMARY KEY,
    user_id INTEGER REFERENCES users(id) ON DELETE CASCADE,
    guest_hash TEXT,
    puzzle_id INTEGER NOT NULL REFERENCES puzzles(id),
    status TEXT NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'completed')),
    state TEXT NOT NULL DEFAULT 'null',
    progress TEXT NOT NULL DEFAULT '{}',
    score INTEGER NOT NULL DEFAULT 0,
    mistakes INTEGER NOT NULL DEFAULT 0,
    hints INTEGER NOT NULL DEFAULT 0,
    paused_at TEXT,
    paused_seconds INTEGER NOT NULL DEFAULT 0,
    time_taken INTEGER,
    started_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    completed_at TEXT,
    CHECK ((user_id IS NULL) <> (guest_hash IS NULL))
);
CREATE UNIQUE INDEX idx_one_active_user ON game_sessions(user_id, puzzle_id)
    WHERE status = 'active' AND user_id IS NOT NULL;
CREATE UNIQUE INDEX idx_one_active_guest ON game_sessions(guest_hash, puzzle_id)
    WHERE status = 'active' AND guest_hash IS NOT NULL;
CREATE INDEX idx_sessions_history ON game_sessions(user_id, status, completed_at);
