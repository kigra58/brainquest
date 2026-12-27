use super::*;
use serde_json::{json, Value};

fn solve(e: &dyn GameEngine, p: &Puzzle) -> Check {
    let mut progress = Progress::default();
    let mut prev = Value::Null;
    let mut last = Check::default();
    for m in e.solution_moves(p) {
        last = e.check(p, &mut progress, &prev, &m).expect("solution move rejected");
        prev = m;
    }
    last
}

#[test]
fn every_game_generates_solvable_puzzles_at_every_difficulty() {
    for e in all() {
        for d in 0..5 {
            for n in 1..=3 {
                let p = e.generate(d, n);
                let result = solve(*e, &p);
                assert!(result.solved, "{} d{d} n{n}: {}", e.slug(), result.message);
            }
        }
    }
}

#[test]
fn generation_is_deterministic() {
    for e in all() {
        assert_eq!(e.generate(2, 7), e.generate(2, 7), "{}", e.slug());
    }
}

#[test]
fn garbage_and_empty_input_never_solves() {
    for e in all() {
        let p = e.generate(0, 1);
        for bad in [Value::Null, json!({}), json!({"cells": [9, 9]}), json!({"path": [999]})] {
            let mut progress = Progress::default();
            let solved = e.check(&p, &mut progress, &Value::Null, &bad).map(|c| c.solved);
            assert!(!solved.unwrap_or(false), "{} accepted {bad}", e.slug());
        }
    }
}

#[test]
fn hints_work_on_a_fresh_puzzle() {
    for e in all() {
        let p = e.generate(1, 2);
        let hint = e
            .hint(&p, &mut Progress::default(), &Value::Null)
            .unwrap_or_else(|_| panic!("{}", e.slug()));
        assert!(!hint.message.is_empty());
    }
}

#[test]
fn content_games_have_enough_puzzles_to_unlock_every_tier() {
    for e in all() {
        for (d, needed) in [3, 5, 7, 10, 1].into_iter().enumerate() {
            assert!(e.count(d as u8) >= needed, "{} d{d}", e.slug());
        }
    }
}

#[test]
fn unique_solution_games_have_exactly_one_solution() {
    for d in 0..5 {
        for n in 1..=5 {
            assert_eq!(crown_grid::solution_count(&crown_grid::CrownGrid.generate(d, n)), 1);
            assert_eq!(sol_luna::solution_count(&sol_luna::SolLuna.generate(d, n)), 1);
            assert_eq!(sudoku::solution_count(&sudoku::Sixfold.generate(d, n)), 1);
        }
    }
}
