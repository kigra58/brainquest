//! Line games: Tic-Tac-Toe, Four in a Row and Gomoku.
use super::rules::BoardGame;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub struct Four;
pub struct TicTacToe;
pub struct Gomoku;

#[derive(Serialize, Deserialize)]
struct State {
    /// 0 empty, otherwise seat + 1.
    cells: Vec<u8>,
    turn: u8,
    /// Winning seat, or -1 for a draw.
    winner: Option<i8>,
    last: Option<usize>,
}

fn wins(cells: &[u8], width: usize, need: usize, at: usize) -> bool {
    let height = cells.len() / width;
    let (r, c) = ((at / width) as isize, (at % width) as isize);
    [(0, 1), (1, 0), (1, 1), (1, -1)].into_iter().any(|(dr, dc)| {
        let count = |sign: isize| {
            (1..need as isize)
                .take_while(|k| {
                    let (y, x) = (r + dr * k * sign, c + dc * k * sign);
                    y >= 0
                        && x >= 0
                        && y < height as isize
                        && x < width as isize
                        && cells[y as usize * width + x as usize] == cells[at]
                })
                .count()
        };
        1 + count(1) + count(-1) >= need
    })
}

fn place(mut s: State, at: usize, width: usize, need: usize) -> Value {
    s.cells[at] = s.turn + 1;
    s.last = Some(at);
    if wins(&s.cells, width, need, at) {
        s.winner = Some(s.turn as i8);
    } else if !s.cells.contains(&0) {
        s.winner = Some(-1);
    }
    s.turn ^= 1;
    json!(s)
}

fn open(state: &Value, seat: u8) -> Result<State, &'static str> {
    let s: State = serde_json::from_value(state.clone()).map_err(|_| "Bad game state")?;
    if s.winner.is_some() {
        return Err("The game is over");
    }
    if s.turn != seat {
        return Err("It is not your turn");
    }
    Ok(s)
}

fn empty(cells: usize) -> Value {
    json!(State { cells: vec![0; cells], turn: 0, winner: None, last: None })
}

impl BoardGame for TicTacToe {
    fn slug(&self) -> &'static str {
        "tictactoe"
    }

    fn name(&self) -> &'static str {
        "Tic-Tac-Toe"
    }

    fn new_state(&self, _: u8) -> Value {
        empty(9)
    }

    fn legal(&self, state: &Value) -> Vec<Value> {
        let Ok(s) = serde_json::from_value::<State>(state.clone()) else { return vec![] };
        if s.winner.is_some() {
            return vec![];
        }
        (0..9).filter(|&i| s.cells[i] == 0).map(|i| json!({ "cell": i })).collect()
    }

    fn apply(&self, state: &Value, seat: u8, mv: &Value) -> Result<Value, &'static str> {
        let s = open(state, seat)?;
        let at = mv["cell"].as_u64().filter(|&i| i < 9).ok_or("Pick a square")? as usize;
        if s.cells[at] != 0 {
            return Err("That square is taken");
        }
        Ok(place(s, at, 3, 3))
    }
}

impl BoardGame for Four {
    fn slug(&self) -> &'static str {
        "four"
    }

    fn name(&self) -> &'static str {
        "Four in a Row"
    }

    fn new_state(&self, _: u8) -> Value {
        empty(42)
    }

    fn legal(&self, state: &Value) -> Vec<Value> {
        let Ok(s) = serde_json::from_value::<State>(state.clone()) else { return vec![] };
        if s.winner.is_some() {
            return vec![];
        }
        (0..7).filter(|&c| s.cells[c] == 0).map(|c| json!({ "col": c })).collect()
    }

    fn apply(&self, state: &Value, seat: u8, mv: &Value) -> Result<Value, &'static str> {
        let s = open(state, seat)?;
        let col = mv["col"].as_u64().filter(|&c| c < 7).ok_or("Pick a column")? as usize;
        let row = (0..6).rev().find(|r| s.cells[r * 7 + col] == 0).ok_or("That column is full")?;
        Ok(place(s, row * 7 + col, 7, 4))
    }
}

impl BoardGame for Gomoku {
    fn slug(&self) -> &'static str {
        "gomoku"
    }

    fn name(&self) -> &'static str {
        "Gomoku"
    }

    fn new_state(&self, _: u8) -> Value {
        empty(225)
    }

    fn legal(&self, state: &Value) -> Vec<Value> {
        let Ok(s) = serde_json::from_value::<State>(state.clone()) else { return vec![] };
        if s.winner.is_some() {
            return vec![];
        }
        (0..225).filter(|&i| s.cells[i] == 0).map(|i| json!({ "cell": i })).collect()
    }

    fn apply(&self, state: &Value, seat: u8, mv: &Value) -> Result<Value, &'static str> {
        let s = open(state, seat)?;
        let at = mv["cell"].as_u64().filter(|&i| i < 225).ok_or("Pick a point")? as usize;
        if s.cells[at] != 0 {
            return Err("That point is taken");
        }
        Ok(place(s, at, 15, 5))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_in_a_column_wins_and_turns_are_enforced() {
        let mut s = Four.new_state(2);
        for (seat, col) in [(0, 0), (1, 1), (0, 0), (1, 1), (0, 0), (1, 1), (0, 0)] {
            assert_eq!(Four.apply(&s, seat ^ 1, &json!({"col": col})), Err("It is not your turn"));
            s = Four.apply(&s, seat, &json!({ "col": col })).unwrap();
        }
        assert_eq!(s["winner"], 0);
        assert!(Four.legal(&s).is_empty());
    }

    #[test]
    fn a_full_board_without_a_line_is_a_draw() {
        let mut s = TicTacToe.new_state(2);
        for (i, cell) in [0, 1, 2, 4, 3, 5, 7, 6, 8].into_iter().enumerate() {
            s = TicTacToe.apply(&s, (i % 2) as u8, &json!({ "cell": cell })).unwrap();
        }
        assert_eq!(s["winner"], -1);
    }
}
