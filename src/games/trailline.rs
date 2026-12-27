//! One continuous path through every square, visiting the numbers in order.
use super::*;
use rand::Rng;
use serde::Deserialize;
use serde_json::{json, Value};

pub struct Trailline;

#[derive(Deserialize)]
struct Board {
    size: usize,
    /// Number printed in each square, 0 for none.
    numbers: Vec<usize>,
}

#[derive(Deserialize)]
struct State {
    path: Vec<usize>,
}

/// Returns how many leading steps of `path` obey the rules.
fn valid_prefix(b: &Board, path: &[usize]) -> usize {
    let n = b.size;
    let mut seen = vec![false; n * n];
    let mut next = 1;
    for (k, &i) in path.iter().enumerate() {
        let adjacent = k == 0 || neighbours(path[k - 1], n, n).any(|j| j == i);
        if i >= n * n || seen[i] || !adjacent {
            return k;
        }
        let number = b.numbers[i];
        if (k == 0 && number != 1) || (number != 0 && number != next) {
            return k;
        }
        if number != 0 {
            next += 1;
        }
        seen[i] = true;
    }
    path.len()
}

impl GameEngine for Trailline {
    fn slug(&self) -> &'static str {
        "trailline"
    }

    fn instructions(&self) -> &'static [&'static str] {
        &[
            "Start at 1 and draw one path that visits the numbers in order.",
            "The path moves up, down, left or right and must cover every square exactly once.",
            "Drag with mouse or finger, or use arrow keys. Step back onto the path to shorten it.",
        ]
    }

    fn generate(&self, difficulty: u8, number: u32) -> Puzzle {
        let d = usize::from(difficulty);
        let n = 4 + d;
        let mut rng = rng(self.slug(), difficulty, number);
        // Start with a snake path and scramble it with "backbite" moves.
        let mut path: Vec<usize> = (0..n * n)
            .map(|k| if (k / n) % 2 == 0 { k } else { (k / n) * n + n - 1 - k % n })
            .collect();
        for _ in 0..n * n * 60 {
            if rng.gen_bool(0.5) {
                path.reverse();
            }
            let options: Vec<usize> = neighbours(path[0], n, n).filter(|&j| j != path[1]).collect();
            if options.is_empty() {
                continue;
            }
            let target = options[rng.gen_range(0..options.len())];
            let at = path.iter().position(|&c| c == target).expect("path covers grid");
            path[..at].reverse();
        }
        let marks = [6, 7, 8, 9, 10][d];
        let mut numbers = vec![0; n * n];
        for m in 0..marks {
            numbers[path[m * (n * n - 1) / (marks - 1)]] = m + 1;
        }
        Puzzle { public: json!({"size": n, "numbers": numbers}), secret: json!(path) }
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
        if s.path.len() > b.size * b.size {
            return invalid("Path is too long");
        }
        let ok = valid_prefix(&b, &s.path);
        let conflicts: Vec<usize> =
            s.path[ok..].iter().copied().filter(|&i| i < b.size * b.size).collect();
        let last = b.numbers.iter().max().copied().unwrap_or(0);
        let solved =
            ok == s.path.len() && ok == b.size * b.size && b.numbers[s.path[ok - 1]] == last;
        let message = if solved {
            "The trail is complete.".into()
        } else if ok < s.path.len() {
            "That step is not allowed".into()
        } else {
            format!("{ok} of {} squares covered", b.size * b.size)
        };
        Ok(Check { solved, conflicts, message, mistakes: u32::from(ok < s.path.len()) })
    }

    fn hint(&self, p: &Puzzle, _: &mut Progress, state: &Value) -> Result<Hint, GameError> {
        let solution: Vec<usize> = parse(&p.secret)?;
        let path = parse::<State>(state).map(|s| s.path).unwrap_or_default();
        let shared = path.iter().zip(&solution).take_while(|(a, b)| a == b).count();
        let upto = (shared + 3).min(solution.len());
        Ok(Hint {
            message: "Follow the highlighted squares from the start of the trail.".into(),
            cells: solution[shared..upto].to_vec(),
            apply: json!({ "path": solution[..upto] }),
        })
    }

    fn solution_moves(&self, p: &Puzzle) -> Vec<Value> {
        vec![json!({ "path": p.secret })]
    }
}
