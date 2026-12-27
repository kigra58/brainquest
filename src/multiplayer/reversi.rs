//! Reversi: trap a line of discs to flip it; the most discs at the end wins.
use super::rules::BoardGame;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub struct Reversi;

#[derive(Serialize, Deserialize)]
struct State {
    /// 0 empty, otherwise seat + 1.
    cells: Vec<u8>,
    turn: u8,
    last: Option<usize>,
    winner: Option<i8>,
    note: String,
}

fn flips(cells: &[u8], at: usize, disc: u8) -> Vec<usize> {
    let mut out = Vec::new();
    if cells[at] != 0 {
        return out;
    }
    for (dr, dc) in [(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1)] {
        let (mut r, mut c) = ((at / 8) as isize + dr, (at % 8) as isize + dc);
        let mut line = Vec::new();
        while (0..8).contains(&r) && (0..8).contains(&c) {
            let i = (r * 8 + c) as usize;
            if cells[i] == disc {
                out.append(&mut line);
                break;
            }
            if cells[i] == 0 {
                break;
            }
            line.push(i);
            (r, c) = (r + dr, c + dc);
        }
    }
    out
}

fn open(cells: &[u8], disc: u8) -> Vec<usize> {
    (0..64).filter(|&i| !flips(cells, i, disc).is_empty()).collect()
}

fn start() -> State {
    let mut cells = vec![0; 64];
    (cells[27], cells[36], cells[28], cells[35]) = (2, 2, 1, 1);
    State { cells, turn: 0, last: None, winner: None, note: String::new() }
}

impl BoardGame for Reversi {
    fn slug(&self) -> &'static str {
        "reversi"
    }

    fn name(&self) -> &'static str {
        "Reversi"
    }

    fn new_state(&self, _: u8) -> Value {
        json!(start())
    }

    fn legal(&self, state: &Value) -> Vec<Value> {
        let Ok(s) = serde_json::from_value::<State>(state.clone()) else { return vec![] };
        if s.winner.is_some() {
            return vec![];
        }
        open(&s.cells, s.turn + 1).into_iter().map(|i| json!({ "cell": i })).collect()
    }

    fn apply(&self, state: &Value, seat: u8, mv: &Value) -> Result<Value, &'static str> {
        let mut s: State = serde_json::from_value(state.clone()).map_err(|_| "Bad game state")?;
        if s.winner.is_some() {
            return Err("The game is over");
        }
        if s.turn != seat {
            return Err("It is not your turn");
        }
        let at = mv["cell"].as_u64().filter(|&i| i < 64).ok_or("Pick a square")? as usize;
        let taken = flips(&s.cells, at, seat + 1);
        if taken.is_empty() {
            return Err("That move flips nothing");
        }
        for i in taken.into_iter().chain([at]) {
            s.cells[i] = seat + 1;
        }
        s.last = Some(at);
        s.note = String::new();
        if !open(&s.cells, (seat ^ 1) + 1).is_empty() {
            s.turn ^= 1;
        } else if !open(&s.cells, seat + 1).is_empty() {
            s.note = "The opponent has no move and passes".into();
        } else {
            let count = |d: u8| s.cells.iter().filter(|&&c| c == d).count();
            let (a, b) = (count(1), count(2));
            s.winner = Some(match a.cmp(&b) {
                std::cmp::Ordering::Greater => 0,
                std::cmp::Ordering::Less => 1,
                std::cmp::Ordering::Equal => -1,
            });
            s.note = format!("{a} to {b}");
        }
        Ok(json!(s))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_moves_flip_one_disc() {
        let s = Reversi.new_state(2);
        assert_eq!(Reversi.legal(&s).len(), 4);
        let s = Reversi.apply(&s, 0, &json!({"cell": 19})).unwrap();
        assert_eq!((s["cells"][27].as_u64(), s["turn"].as_u64()), (Some(1), Some(1)));
        assert!(Reversi.apply(&s, 1, &json!({"cell": 0})).is_err());
    }
}
