CREATE TABLE puzzles (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    game_id INTEGER NOT NULL REFERENCES games(id),
    difficulty INTEGER NOT NULL CHECK (difficulty BETWEEN 0 AND 4),
    number INTEGER NOT NULL CHECK (number >= 1),
    puzzle_data TEXT NOT NULL,
    solution_hash TEXT NOT NULL,
    created_at TEXT NOT NULL,
    UNIQUE (game_id, difficulty, number)
);
