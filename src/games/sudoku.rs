//! Six by six Sudoku with 2x3 boxes.
use super::*;
use rand::seq::SliceRandom;
use rand_chacha::ChaCha8Rng;
use serde::Deserialize;
use serde_json::{json, Value};

pub struct Sixfold;

#[derive(Deserialize)]
struct Board {
    givens: Vec<u8>,
}

#[derive(Deserialize)]
struct State {
    cells: Vec<u8>,
}

fn peers(a: usize, b: usize) -> bool {
    let (ar, ac, br, bc) = (a / 6, a % 6, b / 6, b % 6);
    a != b && (ar == br || ac == bc || (ar / 2 == br / 2 && ac / 3 == bc / 3))
}

fn count(g: &mut [u8], limit: usize) -> usize {
    // Branch on the most constrained empty cell.
    let mut best: Option<(usize, Vec<u8>)> = None;
    for i in 0..36 {
        if g[i] != 0 {
            continue;
        }
        let options: Vec<u8> =
            (1..=6).filter(|&v| (0..36).all(|j| !peers(i, j) || g[j] != v)).collect();
        if best.as_ref().is_none_or(|b| options.len() < b.1.len()) {
            best = Some((i, options));
        }
    }
    let Some((i, options)) = best else { return 1 };
    let mut total = 0;
    for v in options {
        g[i] = v;
        total += count(g, limit - total);
        if total >= limit {
            break;
        }
    }
    g[i] = 0;
    total
}

fn shuffled_groups(rng: &mut ChaCha8Rng, groups: usize, size: usize) -> Vec<usize> {
    let mut order: Vec<usize> = (0..groups).collect();
    order.shuffle(rng);
    order
        .into_iter()
        .flat_map(|g| {
            let mut inner: Vec<usize> = (0..size).map(|k| g * size + k).collect();
            inner.shuffle(rng);
            inner
        })
        .collect()
}

pub fn solution_count(p: &Puzzle) -> usize {
    let b: Board = parse(&p.public).expect("valid puzzle");
    count(&mut b.givens.clone(), 2)
}

fn cells_of(state: &Value, givens: &[u8]) -> Vec<u8> {
    parse::<State>(state)
        .ok()
        .map(|s| s.cells)
        .filter(|c| c.len() == 36)
        .unwrap_or_else(|| givens.to_vec())
}

impl GameEngine for Sixfold {
    fn slug(&self) -> &'static str {
        "sixfold"
    }

    fn instructions(&self) -> &'static [&'static str] {
        &[
            "Fill the grid with the digits 1 to 6.",
            "Every row, column and 2×3 box holds each digit once.",
            "Select a square, then type a digit or use the keypad. Notes mode pencils in options.",
        ]
    }

    fn generate(&self, difficulty: u8, number: u32) -> Puzzle {
        let mut rng = rng(self.slug(), difficulty, number);
        let rows = shuffled_groups(&mut rng, 3, 2);
        let cols = shuffled_groups(&mut rng, 2, 3);
        let mut digits: Vec<u8> = (1..=6).collect();
        digits.shuffle(&mut rng);
        let solution: Vec<u8> = rows
            .iter()
            .flat_map(|&r| cols.iter().map(move |&c| (r, c)))
            .map(|(r, c)| digits[(3 * (r % 2) + r / 2 + c) % 6])
            .collect();

        let target = [24, 20, 17, 14, 11][usize::from(difficulty)];
        let mut givens = solution.clone();
        let mut order: Vec<usize> = (0..36).collect();
        order.shuffle(&mut rng);
        let mut left = 36;
        for i in order {
            if left == target {
                break;
            }
            givens[i] = 0;
            if count(&mut givens.clone(), 2) == 1 {
                left -= 1;
            } else {
                givens[i] = solution[i];
            }
        }
        Puzzle { public: json!({ "givens": givens }), secret: json!(solution) }
    }

    fn check(
        &self,
        p: &Puzzle,
        _: &mut Progress,
        prev: &Value,
        state: &Value,
    ) -> Result<Check, GameError> {
        let b: Board = parse(&p.public)?;
        let s: State = parse(state)?;
        if s.cells.len() != 36
            || s.cells.iter().zip(&b.givens).any(|(&c, &g)| c > 6 || (g != 0 && c != g))
        {
            return invalid("Board does not match the puzzle");
        }
        let solution: Vec<u8> = parse(&p.secret)?;
        let before = cells_of(prev, &b.givens);
        let mistakes = (0..36)
            .filter(|&i| s.cells[i] != 0 && s.cells[i] != before[i] && s.cells[i] != solution[i])
            .count() as u32;
        let bad: Vec<usize> =
            (0..36).filter(|&i| s.cells[i] != 0 && s.cells[i] != solution[i]).collect();
        let solved = s.cells == solution;
        let message = if solved {
            "Grid complete.".into()
        } else if bad.is_empty() {
            format!("{} squares to go", s.cells.iter().filter(|&&c| c == 0).count())
        } else {
            "That digit is not right".into()
        };
        Ok(Check { solved, conflicts: bad, message, mistakes })
    }

    fn hint(&self, p: &Puzzle, _: &mut Progress, state: &Value) -> Result<Hint, GameError> {
        let b: Board = parse(&p.public)?;
        let solution: Vec<u8> = parse(&p.secret)?;
        let cells = cells_of(state, &b.givens);
        let i = (0..36)
            .find(|&i| cells[i] != solution[i])
            .ok_or_else(|| GameError("The board is already complete".into()))?;
        Ok(Hint {
            message: format!("The highlighted square is a {}.", solution[i]),
            cells: vec![i],
            apply: json!({"index": i, "value": solution[i]}),
        })
    }

    fn solution_moves(&self, p: &Puzzle) -> Vec<Value> {
        vec![json!({ "cells": p.secret })]
    }
}
