//! One crown per row, column and colour field; crowns may not touch.
use super::*;
use rand::{seq::SliceRandom, Rng};
use rand_chacha::ChaCha8Rng;
use serde::Deserialize;
use serde_json::{json, Value};

pub struct CrownGrid;

#[derive(Deserialize)]
struct Board {
    size: usize,
    regions: Vec<usize>,
}

#[derive(Deserialize)]
struct State {
    /// 0 empty, 1 crossed out, 2 crown.
    cells: Vec<u8>,
}

/// Finds up to `limit` solutions as one column per row.
fn solve(n: usize, regions: &[usize], limit: usize) -> Vec<Vec<usize>> {
    fn go(
        n: usize,
        reg: &[usize],
        cols: &mut Vec<usize>,
        used: (u16, u16),
        limit: usize,
        out: &mut Vec<Vec<usize>>,
    ) {
        let row = cols.len();
        if row == n {
            out.push(cols.clone());
            return;
        }
        for c in 0..n {
            let region = reg[row * n + c];
            if used.0 & (1 << c) != 0 || used.1 & (1 << region) != 0 {
                continue;
            }
            if cols.last().is_some_and(|&p| p.abs_diff(c) < 2) {
                continue;
            }
            cols.push(c);
            go(n, reg, cols, (used.0 | 1 << c, used.1 | 1 << region), limit, out);
            cols.pop();
            if out.len() >= limit {
                return;
            }
        }
    }
    let mut out = Vec::new();
    go(n, regions, &mut Vec::new(), (0, 0), limit, &mut out);
    out
}

fn connected(n: usize, regions: &[usize], region: usize) -> bool {
    let cells: Vec<usize> = (0..n * n).filter(|&i| regions[i] == region).collect();
    let Some(&start) = cells.first() else { return false };
    let mut seen = vec![start];
    let mut k = 0;
    while k < seen.len() {
        for j in neighbours(seen[k], n, n) {
            if regions[j] == region && !seen.contains(&j) {
                seen.push(j);
            }
        }
        k += 1;
    }
    seen.len() == cells.len()
}

/// Builds regions around a known solution, then reshapes them until it is the only one.
fn build(n: usize, rng: &mut ChaCha8Rng) -> (Vec<usize>, Vec<usize>) {
    loop {
        let mut cols: Vec<usize> = (0..n).collect();
        cols.shuffle(rng);
        if cols.windows(2).any(|w| w[0].abs_diff(w[1]) < 2) {
            continue;
        }
        let mut regions = vec![usize::MAX; n * n];
        for (r, &c) in cols.iter().enumerate() {
            regions[r * n + c] = r;
        }
        while regions.contains(&usize::MAX) {
            let frontier: Vec<(usize, usize)> = (0..n * n)
                .filter(|&i| regions[i] != usize::MAX)
                .flat_map(|i| neighbours(i, n, n).map(move |j| (i, j)))
                .filter(|&(_, j)| regions[j] == usize::MAX)
                .collect();
            let (from, to) = frontier[rng.gen_range(0..frontier.len())];
            regions[to] = regions[from];
        }
        for _ in 0..300 {
            let found = solve(n, &regions, 2);
            let Some(other) = found.iter().find(|s| **s != cols) else {
                return (regions, cols);
            };
            let mut moves = Vec::new();
            for r in 0..n {
                if other[r] != cols[r] {
                    let i = r * n + other[r];
                    moves.extend(
                        neighbours(i, n, n)
                            .filter(|&j| regions[j] != regions[i])
                            .map(|j| (i, regions[j])),
                    );
                }
            }
            moves.shuffle(rng);
            let applied = moves.into_iter().any(|(i, to)| {
                let from = regions[i];
                regions[i] = to;
                let ok = connected(n, &regions, from);
                if !ok {
                    regions[i] = from;
                }
                ok
            });
            if !applied {
                break;
            }
        }
    }
}

pub fn solution_count(p: &Puzzle) -> usize {
    let b: Board = parse(&p.public).expect("valid puzzle");
    solve(b.size, &b.regions, 2).len()
}

fn conflicts(b: &Board, cells: &[u8]) -> Vec<usize> {
    let n = b.size;
    let crowns: Vec<usize> = (0..n * n).filter(|&i| cells[i] == 2).collect();
    let mut bad: Vec<usize> = crowns
        .iter()
        .copied()
        .filter(|&a| {
            crowns.iter().any(|&o| {
                let (dr, dc) = ((a / n).abs_diff(o / n), (a % n).abs_diff(o % n));
                a != o
                    && (dr == 0 || dc == 0 || b.regions[a] == b.regions[o] || (dr <= 1 && dc <= 1))
            })
        })
        .collect();
    bad.sort_unstable();
    bad
}

fn cells_of(state: &Value, n: usize) -> Vec<u8> {
    parse::<State>(state)
        .ok()
        .map(|s| s.cells)
        .filter(|c| c.len() == n * n)
        .unwrap_or_else(|| vec![0; n * n])
}

impl GameEngine for CrownGrid {
    fn slug(&self) -> &'static str {
        "crown-grid"
    }

    fn instructions(&self) -> &'static [&'static str] {
        &[
            "Place exactly one crown in every row, every column and every colour field.",
            "Two crowns may never touch, not even at a corner.",
            "Click a square to cycle: empty, cross, crown. Keyboard: arrows to move, Enter to cycle.",
        ]
    }

    fn generate(&self, difficulty: u8, number: u32) -> Puzzle {
        let n = 5 + usize::from(difficulty);
        let (regions, cols) = build(n, &mut rng(self.slug(), difficulty, number));
        Puzzle { public: json!({"size": n, "regions": regions}), secret: json!(cols) }
    }

    fn check(
        &self,
        p: &Puzzle,
        _: &mut Progress,
        prev: &Value,
        state: &Value,
    ) -> Result<Check, GameError> {
        let b: Board = parse(&p.public)?;
        let n = b.size;
        let s: State = parse(state)?;
        if s.cells.len() != n * n || s.cells.iter().any(|&c| c > 2) {
            return invalid("Board does not match the puzzle");
        }
        let solution: Vec<usize> = parse(&p.secret)?;
        let before = cells_of(prev, n);
        let mistakes = (0..n * n)
            .filter(|&i| s.cells[i] == 2 && before[i] != 2 && solution[i / n] != i % n)
            .count() as u32;
        let bad = conflicts(&b, &s.cells);
        let crowns = s.cells.iter().filter(|&&c| c == 2).count();
        let solved = crowns == n && bad.is_empty();
        let message = if solved {
            "Every crown has its place.".into()
        } else if bad.is_empty() {
            format!("{crowns} of {n} crowns placed")
        } else {
            "Some crowns break a rule".into()
        };
        Ok(Check { solved, conflicts: bad, message, mistakes })
    }

    fn hint(&self, p: &Puzzle, _: &mut Progress, state: &Value) -> Result<Hint, GameError> {
        let b: Board = parse(&p.public)?;
        let n = b.size;
        let solution: Vec<usize> = parse(&p.secret)?;
        let cells = cells_of(state, n);
        let wrong = (0..n * n).find(|&i| cells[i] == 2 && solution[i / n] != i % n);
        let (i, value, message) = match wrong {
            Some(i) => (i, 1, "This crown is in the wrong square."),
            None => {
                let row = (0..n).find(|&r| cells[r * n + solution[r]] != 2).unwrap_or(0);
                (row * n + solution[row], 2, "A crown belongs here.")
            }
        };
        Ok(Hint {
            message: message.into(),
            cells: vec![i],
            apply: json!({"index": i, "value": value}),
        })
    }

    fn solution_moves(&self, p: &Puzzle) -> Vec<Value> {
        let cols: Vec<usize> = parse(&p.secret).unwrap_or_default();
        let n = cols.len();
        let mut cells = vec![0u8; n * n];
        for (r, c) in cols.into_iter().enumerate() {
            cells[r * n + c] = 2;
        }
        vec![json!({ "cells": cells })]
    }
}
