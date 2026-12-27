CREATE TABLE achievements (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    code TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    description TEXT NOT NULL,
    xp_reward INTEGER NOT NULL CHECK (xp_reward >= 0),
    metric TEXT NOT NULL CHECK (metric IN
        ('completed','streak','perfect','speed','game_types','expert','level')),
    threshold INTEGER NOT NULL CHECK (threshold > 0)
);
INSERT INTO achievements (code, name, description, xp_reward, metric, threshold) VALUES
 ('first_steps','First Steps','Complete your first puzzle.',10,'completed',1),
 ('brain_starter','Brain Starter','Complete 10 puzzles.',25,'completed',10),
 ('consistency','Consistency','Reach a 7-day streak.',40,'streak',7),
 ('dedicated_mind','Dedicated Mind','Reach a 30-day streak.',150,'streak',30),
 ('puzzle_master','Puzzle Master','Complete 100 puzzles.',200,'completed',100),
 ('perfect_solver','Perfect Solver','Complete a puzzle without mistakes or hints.',20,'perfect',1),
 ('speed_thinker','Speed Thinker','Complete a puzzle within its target time.',20,'speed',1),
 ('explorer','Explorer','Play all nine game types.',60,'game_types',9),
 ('expert_mind','Expert Mind','Complete an Expert puzzle.',100,'expert',1),
 ('rising_thinker','Rising Thinker','Reach level 5.',30,'level',5),
 ('seasoned_thinker','Seasoned Thinker','Reach level 10.',80,'level',10);
