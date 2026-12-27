CREATE TABLE user_progress (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    game_id INTEGER NOT NULL REFERENCES games(id),
    current_level INTEGER NOT NULL DEFAULT 1,
    unlocked_difficulty INTEGER NOT NULL DEFAULT 0 CHECK (unlocked_difficulty BETWEEN 0 AND 4),
    completed_count INTEGER NOT NULL DEFAULT 0,
    total_xp INTEGER NOT NULL DEFAULT 0,
    updated_at TEXT NOT NULL,
    UNIQUE (user_id, game_id)
);
CREATE TABLE completed_puzzles (
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    puzzle_id INTEGER NOT NULL REFERENCES puzzles(id),
    completed_at TEXT NOT NULL,
    PRIMARY KEY (user_id, puzzle_id)
);
CREATE TABLE user_stats (
    user_id INTEGER PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
    total_xp INTEGER NOT NULL DEFAULT 0 CHECK (total_xp >= 0),
    current_level INTEGER NOT NULL DEFAULT 1,
    current_streak INTEGER NOT NULL DEFAULT 0,
    longest_streak INTEGER NOT NULL DEFAULT 0,
    total_games_completed INTEGER NOT NULL DEFAULT 0,
    total_play_time INTEGER NOT NULL DEFAULT 0,
    perfect_count INTEGER NOT NULL DEFAULT 0,
    speed_count INTEGER NOT NULL DEFAULT 0,
    last_activity_date TEXT,
    updated_at TEXT NOT NULL
);
CREATE TABLE levels (level INTEGER PRIMARY KEY, total_xp INTEGER NOT NULL UNIQUE);
INSERT INTO levels VALUES (1,0),(2,100),(3,250),(4,450),(5,700),(6,1000),(7,1400),(8,1900),(9,2500),(10,3200);
CREATE TABLE xp_events (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    amount INTEGER NOT NULL CHECK (amount >= 0),
    source_key TEXT NOT NULL,
    created_at TEXT NOT NULL,
    UNIQUE (user_id, source_key)
);
CREATE INDEX idx_xp_events_time ON xp_events(created_at, user_id);
