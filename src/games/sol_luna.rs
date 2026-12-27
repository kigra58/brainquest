//! Fill the grid with suns (1) and moons (2).
use super::*;
use rand::{seq::SliceRandom, Rng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub struct SolLuna;

#[derive(Serialize, Deserialize, Clone)]
struct Link {
    a: usize,
    b: usize,
    same: bool,
}

#[derive(Deserialize)]
struct Board {
    size: usize,
    givens: Vec<u8>,
    links: Vec<Link>,
}

#[derive(Deserialize)]
struct State {
    cells: Vec<u8>,
}

/// Indices of cells that break a rule.
fn conflicts(n: usize, links: &[Link], g: &[u8]) -> Vec<usize> {
    let mut bad = vec![false; n * n];
    for line in 0..n {
        for (start, step) in [(line * n, 1), (line, n)] {
            let idx: Vec<usize> = (0..n).map(|k| start + k * step).collect();
            for v in [1, 2] {
                if idx.iter().filter(|&&i| g[i] == v).count() > n / 2 {
                    idx.iter().filter(|&&i| g[i] == v).for_each(|&i| bad[i] = true);
                }
            }
            for w in idx.windows(3) {
                if g[w[0]] != 0 && g[w[0]] == g[w[1]] && g[w[1]] == g[w[2]] {
                    w.iter().for_each(|&i| bad[i] = true);
                }
            }
        }
    }
    for l in links {
        if g[l.a] != 0 && g[l.b] != 0 && (g[l.a] == g[l.b]) != l.same {
            bad[l.a] = true;
            bad[l.b] = true;
        }
    }
    (0..n * n).filter(|&i| bad[i]).collect()
}

/// Whether the value just placed at `i` is still legal.
fn fits(n: usize, links: &[Link], g: &[u8], i: usize) -> bool {
    let (r, c, v) = (i / n, i % n, g[i]);
    for (start, step, pos) in [(r * n, 1, c), (c, n, r)] {
        let at = |k: usize| g[start + k * step];
        if (0..n).filter(|&k| at(k) == v).count() > n / 2 {
            return false;
        }
        for s in pos.saturating_sub(2)..=pos.min(n - 3) {
            if at(s) == v && at(s + 1) == v && at(s + 2) == v {
                return false;
            }
        }
    }
    links.iter().all(|l| {
        (l.a != i && l.b != i) || g[l.a] == 0 || g[l.b] == 0 || (g[l.a] == g[l.b]) == l.same
    })
}

fn search(
    n: usize,
    links: &[Link],
    g: &mut [u8],
    limit: usize,
    count: &mut usize,
    order: Option<&mut ChaCha8Rng>,
) -> bool {
    let Some(i) = g.iter().position(|&v| v == 0) else {
        *count += 1;
        return *count >= limit;
    };
    let mut values = [1, 2];
    let mut order = order;
    if let Some(rng) = order.as_deref_mut() {
        values.shuffle(rng);
    }
    for v in values {
        g[i] = v;
        if fits(n, links, g, i) && search(n, links, g, limit, count, order.as_deref_mut()) {
            return true;
        }
    }
    g[i] = 0;
    false
}

fn count_solutions(n: usize, links: &[Link], givens: &[u8]) -> usize {
    let mut count = 0;
    search(n, links, &mut givens.to_vec(), 2, &mut count, None);
    count
}

pub fn solution_count(p: &Puzzle) -> usize {
    let b: Board = parse(&p.public).expect("valid puzzle");
    count_solutions(b.size, &b.links, &b.givens)
}

fn cells_of(state: &Value, b: &Board) -> Vec<u8> {
    parse::<State>(state)
        .ok()
        .map(|s| s.cells)
        .filter(|c| c.len() == b.givens.len())
        .unwrap_or_else(|| b.givens.clone())
}

impl GameEngine for SolLuna {
    fn slug(&self) -> &'static str {
        "sol-luna"
    }

    fn instructions(&self) -> &'static [&'static str] {
        &[
            "Fill every square with a sun or a moon.",
            "Each row and column holds the same number of suns and moons.",
            "Never place three identical symbols next to each other in a line.",
            "Squares joined by = match; squares joined by × differ.",
            "Click a square to cycle: empty, sun, moon.",
        ]
    }

    fn generate(&self, difficulty: u8, number: u32) -> Puzzle {
        let d = usize::from(difficulty);
        let n = [4, 6, 6, 8, 8][d];
        let mut rng = rng(self.slug(), difficulty, number);
        let mut solution = vec![0u8; n * n];
        search(n, &[], &mut solution, 1, &mut 0, Some(&mut rng));

        let mut links = Vec::new();
        let wanted = [3, 6, 6, 10, 9][d];
        while links.len() < wanted {
            let a = rng.gen_range(0..n * n);
            let near: Vec<usize> = neighbours(a, n, n).filter(|&b| b > a).collect();
            let Some(&b) = near.choose(&mut rng) else { continue };
            if !links.iter().any(|l: &Link| l.a == a && l.b == b) {
                links.push(Link { a, b, same: solution[a] == solution[b] });
            }
        }

        let mut givens = solution.clone();
        let mut order: Vec<usize> = (0..n * n).collect();
        order.shuffle(&mut rng);
        for &i in &order {
            givens[i] = 0;
            if count_solutions(n, &links, &givens) != 1 {
                givens[i] = solution[i];
            }
        }
        // Easier tiers get a few extra starting symbols.
        let extra = [3, 6, 3, 3, 0][d];
        for &i in order.iter().filter(|&&i| givens[i] == 0).take(extra).collect::<Vec<_>>() {
            givens[i] = solution[i];
        }
        Puzzle {
            public: json!({"size": n, "givens": givens, "links": links}),
            secret: json!(solution),
        }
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
        if s.cells.len() != b.givens.len()
            || s.cells.iter().zip(&b.givens).any(|(&c, &g)| c > 2 || (g != 0 && c != g))
        {
            return invalid("Board does not match the puzzle");
        }
        let solution: Vec<u8> = parse(&p.secret)?;
        let before = cells_of(prev, &b);
        let bad = conflicts(b.size, &b.links, &s.cells);
        // Cycling passes through a wrong symbol, so only count entries that break a rule.
        let mistakes =
            bad.iter().any(|&i| s.cells[i] != before[i] && s.cells[i] != solution[i]) as u32;
        let solved = bad.is_empty() && !s.cells.contains(&0);
        let message = if solved {
            "Day and night are in balance.".into()
        } else if bad.is_empty() {
            format!("{} squares to go", s.cells.iter().filter(|&&c| c == 0).count())
        } else {
            "Some squares break a rule".into()
        };
        Ok(Check { solved, conflicts: bad, message, mistakes })
    }

    fn hint(&self, p: &Puzzle, _: &mut Progress, state: &Value) -> Result<Hint, GameError> {
        let b: Board = parse(&p.public)?;
        let solution: Vec<u8> = parse(&p.secret)?;
        let cells = cells_of(state, &b);
        let i = (0..cells.len())
            .find(|&i| cells[i] != 0 && cells[i] != solution[i])
            .or_else(|| cells.iter().position(|&c| c == 0))
            .ok_or_else(|| GameError("The board is already complete".into()))?;
        let name = if solution[i] == 1 { "sun" } else { "moon" };
        Ok(Hint {
            message: format!("The highlighted square holds a {name}."),
            cells: vec![i],
            apply: json!({"index": i, "value": solution[i]}),
        })
    }

    fn solution_moves(&self, p: &Puzzle) -> Vec<Value> {
        vec![json!({ "cells": p.secret })]
    }
}
