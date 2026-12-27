CREATE TABLE games (
    id INTEGER PRIMARY KEY,
    slug TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    description TEXT NOT NULL,
    skill_category TEXT NOT NULL,
    is_active INTEGER NOT NULL DEFAULT 1 CHECK (is_active IN (0, 1))
);
INSERT INTO games (id, slug, name, description, skill_category) VALUES
 (1,'crown-grid','Crown Grid','Seat one crown in every row, column and colour field.','Logical reasoning'),
 (2,'sol-luna','Sol & Luna','Balance suns and moons without three in a line.','Pattern recognition'),
 (3,'common-thread','Common Thread','Find what links five clues, using as few as you can.','Analytical thinking'),
 (4,'word-rungs','Word Rungs','Climb from one word to another, one letter at a time.','Vocabulary'),
 (5,'trailline','Trailline','Draw one path through every square, numbers in order.','Spatial reasoning'),
 (6,'sixfold','Mini Sudoku','Fill the six by six grid with digits one to six.','Concentration'),
 (7,'quiltwork','Quiltwork','Turn, flip and fit every patch onto the quilt.','Visual thinking'),
 (8,'letter-trail','Letter Trail','Link neighbouring letters into as many words as you can.','Word recognition'),
 (9,'sumbreak','Sumbreak','Merge number tiles until only the target remains.','Mathematical thinking');
