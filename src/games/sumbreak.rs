//! Merge tiles with arithmetic until a single tile equal to the target remains.
use super::*;
use rand::{seq::SliceRandom, Rng};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub struct Sumbreak;

const LIMIT: i64 = 9999;

#[derive(Deserialize)]
struct Board {
    width: usize,
    tiles: Vec<i64>,
    ops: Vec<char>,
    target: i64,
}

#[derive(Deserialize, Serialize, Clone, Copy)]
struct Move {
    from: usize,
    to: usize,
    op: char,
}

#[derive(Deserialize)]
struct State {
    moves: Vec<Move>,
}

/// Tiles can merge when they share a row or column with only empty squares between them.
fn reachable(width: usize, tiles: &[i64], a: usize, b: usize) -> bool {
    if a == b || a >= tiles.len() || b >= tiles.len() || tiles[a] == 0 || tiles[b] == 0 {
        return false;
    }
    let (lo, hi) = (a.min(b), a.max(b));
    let step = if lo / width == hi / width {
        1
    } else if lo % width == hi % width {
        width
    } else {
        return false;
    };
    (lo + step..hi).step_by(step).all(|i| tiles[i] == 0)
}

/// The dragged tile is the left operand. Results must be whole and positive.
fn apply(op: char, a: i64, b: i64) -> Option<i64> {
    let v = match op {
        '+' => a + b,
        '-' => a - b,
        '*' => a * b,
        '/' if b != 0 && a % b == 0 => a / b,
        _ => return None,
    };
    (v > 0 && v <= LIMIT).then_some(v)
}

fn replay(b: &Board, moves: &[Move]) -> Result<Vec<i64>, GameError> {
    let mut tiles = b.tiles.clone();
    for m in moves {
        if !b.ops.contains(&m.op) || !reachable(b.width, &tiles, m.from, m.to) {
            return invalid("Those tiles cannot be merged");
        }
        let Some(v) = apply(m.op, tiles[m.from], tiles[m.to]) else {
            return invalid("The result must be a positive whole number up to 9999");
        };
        tiles[m.to] = v;
        tiles[m.from] = 0;
    }
    Ok(tiles)
}

fn is_solved(tiles: &[i64], target: i64) -> bool {
    let mut left = tiles.iter().filter(|&&t| t != 0);
    left.next() == Some(&target) && left.next().is_none()
}

/// Depth first search from the current tiles, with a work budget.
fn search(b: &Board, tiles: &mut Vec<i64>, path: &mut Vec<Move>, budget: &mut u32) -> bool {
    if tiles.iter().filter(|&&t| t != 0).count() == 1 {
        return is_solved(tiles, b.target);
    }
    for from in 0..tiles.len() {
        for to in 0..tiles.len() {
            if !reachable(b.width, tiles, from, to) {
                continue;
            }
            for &op in &b.ops {
                let (x, y) = (tiles[from], tiles[to]);
                let Some(v) = apply(op, x, y) else { continue };
                if *budget == 0 {
                    return false;
                }
                *budget -= 1;
                (tiles[from], tiles[to]) = (0, v);
                path.push(Move { from, to, op });
                if search(b, tiles, path, budget) {
                    return true;
                }
                path.pop();
                (tiles[from], tiles[to]) = (x, y);
            }
        }
    }
    false
}

impl GameEngine for Sumbreak {
    fn slug(&self) -> &'static str {
        "sumbreak"
    }

    fn instructions(&self) -> &'static [&'static str] {
        &[
            "Pick a tile, pick an operation, then pick a second tile in the same row or column.",
            "Only empty squares may lie between them. The result replaces the second tile.",
            "The first tile is the left side of the sum. Results must be positive whole numbers.",
            "Win by finishing with one tile that equals the target.",
        ]
    }

    fn generate(&self, difficulty: u8, number: u32) -> Puzzle {
        let d = usize::from(difficulty);
        let (width, height) = [(2, 2), (3, 2), (3, 2), (3, 3), (4, 3)][d];
        let ops: &[char] = match d {
            0 | 1 => &['+', '-'],
            2 => &['+', '-', '*'],
            _ => &['+', '-', '*', '/'],
        };
        let max = [6, 9, 9, 12, 12][d];
        let mut rng = rng(self.slug(), difficulty, number);
        loop {
            let start: Vec<i64> = (0..width * height).map(|_| rng.gen_range(1..=max)).collect();
            let mut tiles = start.clone();
            let mut moves = Vec::new();
            loop {
                let mut options = Vec::new();
                for from in 0..tiles.len() {
                    for to in 0..tiles.len() {
                        if reachable(width, &tiles, from, to) {
                            options.extend(
                                ops.iter()
                                    .filter(|&&op| apply(op, tiles[from], tiles[to]).is_some())
                                    .map(|&op| Move { from, to, op }),
                            );
                        }
                    }
                }
                let Some(&m) = options.choose(&mut rng) else { break };
                tiles[m.to] = apply(m.op, tiles[m.from], tiles[m.to]).expect("filtered");
                tiles[m.from] = 0;
                moves.push(m);
            }
            if moves.len() == width * height - 1 {
                let target = tiles.iter().sum::<i64>();
                if target <= 500 {
                    return Puzzle {
                        public: json!({"width": width, "tiles": start, "ops": ops, "target": target}),
                        secret: json!(moves),
                    };
                }
            }
        }
    }

    fn check(
        &self,
        p: &Puzzle,
        _: &mut Progress,
        _: &Value,
        state: &Value,
    ) -> Result<Check, GameError> {
        let b: Board = parse(&p.public)?;
        let s: State = parse(state)?;
        if s.moves.len() >= b.tiles.len() {
            return invalid("Too many moves");
        }
        let tiles = replay(&b, &s.moves)?;
        let solved = is_solved(&tiles, b.target);
        let left = tiles.iter().filter(|&&t| t != 0).count();
        let message = if solved {
            "Target forged.".into()
        } else if left == 1 {
            "One tile left, but not the target. Undo and try again.".into()
        } else {
            format!("{left} tiles left after {} moves", s.moves.len())
        };
        Ok(Check { solved, conflicts: vec![], message, mistakes: 0 })
    }

    fn hint(&self, p: &Puzzle, _: &mut Progress, state: &Value) -> Result<Hint, GameError> {
        let b: Board = parse(&p.public)?;
        let done = parse::<State>(state).map(|s| s.moves).unwrap_or_default();
        let solution: Vec<Move> = parse(&p.secret)?;
        let mut tiles = replay(&b, &done).unwrap_or_else(|_| b.tiles.clone());
        let mut path = Vec::new();
        let on_track = done.len() < solution.len()
            && done
                .iter()
                .zip(&solution)
                .all(|(a, s)| (a.from, a.to, a.op) == (s.from, s.to, s.op));
        let next = if on_track {
            Some(solution[done.len()])
        } else if search(&b, &mut tiles, &mut path, &mut 200_000) {
            path.first().copied()
        } else {
            None
        };
        Ok(match next {
            Some(m) => Hint {
                message: format!("Try merging the highlighted tiles with {}.", m.op),
                cells: vec![m.from, m.to],
                apply: Value::Null,
            },
            None => Hint {
                message: "This line looks like a dead end. Undo or reset.".into(),
                ..Hint::default()
            },
        })
    }

    fn solution_moves(&self, p: &Puzzle) -> Vec<Value> {
        vec![json!({ "moves": p.secret })]
    }
}
