//! Fit every patch (which may be turned or flipped) onto the board.
//! Each patch must cover exactly one numbered square showing its size.
use super::*;
use rand::{seq::SliceRandom, Rng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub struct Quiltwork;

type Shape = Vec<(i32, i32)>;

#[derive(Deserialize)]
struct Board {
    width: usize,
    clues: Vec<usize>,
    pieces: Vec<Shape>,
}

#[derive(Deserialize, Serialize, Clone)]
struct Placement {
    piece: usize,
    cells: Vec<usize>,
}

#[derive(Deserialize)]
struct State {
    placements: Vec<Placement>,
}

/// Moves a shape to the origin in a fixed order so congruent placements compare equal.
fn normalise(mut s: Shape) -> Shape {
    let r = s.iter().map(|p| p.0).min().unwrap_or(0);
    let c = s.iter().map(|p| p.1).min().unwrap_or(0);
    s.iter_mut().for_each(|p| *p = (p.0 - r, p.1 - c));
    s.sort_unstable();
    s
}

fn orientations(s: &Shape) -> Vec<Shape> {
    let mut out = Vec::new();
    for flip in [1, -1] {
        let mut cur: Shape = s.iter().map(|&(r, c)| (r, c * flip)).collect();
        for _ in 0..4 {
            cur = cur.iter().map(|&(r, c)| (c, -r)).collect();
            out.push(normalise(cur.clone()));
        }
    }
    out
}

fn partition(w: usize, rng: &mut ChaCha8Rng) -> Vec<Vec<usize>> {
    loop {
        let mut used = vec![false; w * w];
        let mut pieces: Vec<Vec<usize>> = Vec::new();
        while let Some(start) = used.iter().position(|&u| !u) {
            let want = rng.gen_range(3..=5);
            let mut piece = vec![start];
            used[start] = true;
            while piece.len() < want {
                let frontier: Vec<usize> =
                    piece.iter().flat_map(|&i| neighbours(i, w, w)).filter(|&j| !used[j]).collect();
                let Some(&next) = frontier.choose(rng) else { break };
                used[next] = true;
                piece.push(next);
            }
            pieces.push(piece);
        }
        if pieces.iter().all(|p| p.len() >= 2) {
            return pieces;
        }
    }
}

/// Validates the placements made so far; returns the number of covered squares.
fn inspect(b: &Board, placements: &[Placement]) -> Result<usize, GameError> {
    let w = b.width;
    let mut covered = vec![false; w * w];
    let mut used = vec![false; b.pieces.len()];
    for p in placements {
        let Some(shape) = b.pieces.get(p.piece) else { return invalid("Unknown patch") };
        if std::mem::replace(&mut used[p.piece], true) {
            return invalid("A patch was used twice");
        }
        for &i in &p.cells {
            if i >= w * w || std::mem::replace(&mut covered[i], true) {
                return invalid("Patches overlap or leave the board");
            }
        }
        let placed = normalise(p.cells.iter().map(|&i| ((i / w) as i32, (i % w) as i32)).collect());
        if !orientations(shape).contains(&placed) {
            return invalid("Those squares do not match the patch");
        }
        let clues: Vec<usize> = p.cells.iter().map(|&i| b.clues[i]).filter(|&c| c > 0).collect();
        if clues != [shape.len()] {
            return invalid("A patch must cover exactly one number, equal to its size");
        }
    }
    Ok(covered.iter().filter(|&&c| c).count())
}

impl GameEngine for Quiltwork {
    fn slug(&self) -> &'static str {
        "quiltwork"
    }

    fn instructions(&self) -> &'static [&'static str] {
        &[
            "Cover the whole board using every patch once.",
            "Each patch must cover exactly one numbered square, and the number is the patch size.",
            "Select a patch, rotate (R) or flip (F) it, then click a square. The patch's first \
             square (marked with a dot) lands there. Click a placed patch to lift it.",
        ]
    }

    fn generate(&self, difficulty: u8, number: u32) -> Puzzle {
        let w = [4, 5, 6, 6, 7][usize::from(difficulty)];
        let mut rng = rng(self.slug(), difficulty, number);
        let mut parts = partition(w, &mut rng);
        parts.shuffle(&mut rng);
        let mut clues = vec![0; w * w];
        let mut pieces = Vec::new();
        for cells in &parts {
            clues[cells[rng.gen_range(0..cells.len())]] = cells.len();
            let shape: Shape = cells.iter().map(|&i| ((i / w) as i32, (i % w) as i32)).collect();
            let turns = orientations(&normalise(shape));
            // Harder tiers hand out patches in an arbitrary orientation.
            let pick = if difficulty == 0 { 3 } else { rng.gen_range(0..turns.len()) };
            pieces.push(turns[pick].clone());
        }
        let solution: Vec<Placement> = parts
            .into_iter()
            .enumerate()
            .map(|(piece, cells)| Placement { piece, cells })
            .collect();
        Puzzle {
            public: json!({"width": w, "clues": clues, "pieces": pieces}),
            secret: json!(solution),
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
        if s.placements.len() > b.pieces.len() {
            return invalid("Too many patches");
        }
        let covered = inspect(&b, &s.placements)?;
        let solved = s.placements.len() == b.pieces.len() && covered == b.width * b.width;
        let message = if solved {
            "The quilt is complete.".into()
        } else {
            format!("{} of {} patches placed", s.placements.len(), b.pieces.len())
        };
        Ok(Check { solved, conflicts: vec![], message, mistakes: 0 })
    }

    fn hint(&self, p: &Puzzle, _: &mut Progress, state: &Value) -> Result<Hint, GameError> {
        let solution: Vec<Placement> = parse(&p.secret)?;
        let mine = parse::<State>(state).map(|s| s.placements).unwrap_or_default();
        let same = |a: &Placement, b: &Placement| {
            let mut x = a.cells.clone();
            let mut y = b.cells.clone();
            x.sort_unstable();
            y.sort_unstable();
            a.piece == b.piece && x == y
        };
        let next = solution
            .iter()
            .find(|s| !mine.iter().any(|m| same(m, s)))
            .ok_or_else(|| GameError("The quilt is already complete".into()))?;
        Ok(Hint {
            message: "The highlighted squares take one patch.".into(),
            cells: next.cells.clone(),
            apply: json!(next),
        })
    }

    fn solution_moves(&self, p: &Puzzle) -> Vec<Value> {
        vec![json!({ "placements": p.secret })]
    }
}
