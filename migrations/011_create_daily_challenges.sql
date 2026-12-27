CREATE TABLE daily_challenges (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    challenge_date TEXT NOT NULL,
    puzzle_id INTEGER NOT NULL REFERENCES puzzles(id),
    bonus_xp INTEGER NOT NULL CHECK (bonus_xp >= 0),
    UNIQUE (challenge_date, puzzle_id)
);
CREATE TABLE user_daily_challenges (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    challenge_id INTEGER NOT NULL REFERENCES daily_challenges(id),
    challenge_date TEXT NOT NULL,
    completed_at TEXT,
    reward_claimed INTEGER NOT NULL DEFAULT 0 CHECK (reward_claimed IN (0, 1)),
    UNIQUE (user_id, challenge_date)
);
