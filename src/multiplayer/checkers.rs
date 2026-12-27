//! English draughts: captures are compulsory and a jumping piece must keep jumping.
use super::rules::BoardGame;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub struct Checkers;

/// Half moves without a capture or a plain piece advancing before the game is drawn.
const QUIET_LIMIT: u32 = 80;

/// `r`/`R` belong to seat 0 (moving up), `b`/`B` to seat 1; capitals are kings.
#[derive(Serialize, Deserialize)]
struct State {
    board: String,
    turn: u8,
    /// The piece that is in the middle of a multiple jump.
    chain: Option<usize>,
    quiet: u32,
    last: Option<[usize; 2]>,
    winner: Option<i8>,
    note: String,
}

fn owner(p: u8) -> Option<u8> {
    match p.to_ascii_lowercase() {
        b'r' => Some(0),
        b'b' => Some(1),
        _ => None,
    }
}

fn step(i: usize, dr: isize, dc: isize) -> Option<usize> {
    let (r, c) = ((i / 8) as isize + dr, (i % 8) as isize + dc);
    ((0..8).contains(&r) && (0..8).contains(&c)).then(|| (r * 8 + c) as usize)
}

/// Simple moves (`jumps == false`) or captures for one piece.
fn from_square(b: &[u8], i: usize, jumps: bool) -> Vec<(usize, usize)> {
    let piece = b[i];
    let Some(side) = owner(piece) else { return vec![] };
    let forward: &[isize] = match (piece.is_ascii_uppercase(), side) {
        (true, _) => &[-1, 1],
        (false, 0) => &[-1],
        _ => &[1],
    };
    let mut out = Vec::new();
    for &dr in forward {
        for dc in [-1, 1] {
            let Some(near) = step(i, dr, dc) else { continue };
            if !jumps {
                if b[near] == b'.' {
                    out.push((i, near));
                }
            } else if owner(b[near]) == Some(side ^ 1) {
                if let Some(far) = step(near, dr, dc).filter(|&f| b[f] == b'.') {
                    out.push((i, far));
                }
            }
        }
    }
    out
}

fn moves(s: &State) -> Vec<(usize, usize)> {
    let b = s.board.as_bytes();
    if let Some(i) = s.chain {
        return from_square(b, i, true);
    }
    let mine: Vec<usize> = (0..64).filter(|&i| owner(b[i]) == Some(s.turn)).collect();
    let jumps: Vec<_> = mine.iter().flat_map(|&i| from_square(b, i, true)).collect();
    if jumps.is_empty() {
        mine.iter().flat_map(|&i| from_square(b, i, false)).collect()
    } else {
        jumps
    }
}

fn start() -> State {
    let board = (0..64)
        .map(|i| match (i / 8, (i / 8 + i % 8) % 2) {
            (0..=2, 1) => 'b',
            (5..=7, 1) => 'r',
            _ => '.',
        })
        .collect();
    State { board, turn: 0, chain: None, quiet: 0, last: None, winner: None, note: String::new() }
}

impl BoardGame for Checkers {
    fn slug(&self) -> &'static str {
        "checkers"
    }

    fn name(&self) -> &'static str {
        "Checkers"
    }

    fn new_state(&self, _: u8) -> Value {
        json!(start())
    }

    fn legal(&self, state: &Value) -> Vec<Value> {
        let Ok(s) = serde_json::from_value::<State>(state.clone()) else { return vec![] };
        if s.winner.is_some() {
            return vec![];
        }
        moves(&s).into_iter().map(|(from, to)| json!({"from": from, "to": to})).collect()
    }

    fn apply(&self, state: &Value, seat: u8, mv: &Value) -> Result<Value, &'static str> {
        let mut s: State = serde_json::from_value(state.clone()).map_err(|_| "Bad game state")?;
        if s.winner.is_some() {
            return Err("The game is over");
        }
        if s.turn != seat {
            return Err("It is not your turn");
        }
        let (from, to) = moves(&s)
            .into_iter()
            .find(|&(f, t)| {
                mv["from"].as_u64() == Some(f as u64) && mv["to"].as_u64() == Some(t as u64)
            })
            .ok_or("That move is not allowed (a capture must be taken)")?;
        let mut b = s.board.into_bytes();
        let jump = (from / 8).abs_diff(to / 8) == 2;
        let man = b[from].is_ascii_lowercase();
        b[to] = b[from];
        b[from] = b'.';
        if jump {
            b[(from + to) / 2] = b'.';
        }
        let crowned = man && to / 8 == if seat == 0 { 0 } else { 7 };
        if crowned {
            b[to] = b[to].to_ascii_uppercase();
        }
        s.quiet = if jump || man { 0 } else { s.quiet + 1 };
        s.last = Some([from, to]);
        // Being crowned ends the turn.
        let more = jump && !crowned && !from_square(&b, to, true).is_empty();
        s.board = String::from_utf8(b).map_err(|_| "Bad board")?;
        if more {
            s.chain = Some(to);
            s.note = "Jump again".into();
        } else {
            s.chain = None;
            s.turn ^= 1;
            s.note = String::new();
            if moves(&s).is_empty() {
                s.winner = Some(seat as i8);
                s.note = "No moves left for the opponent".into();
            } else if s.quiet >= QUIET_LIMIT {
                s.winner = Some(-1);
                s.note = "Draw: no progress".into();
            }
        }
        Ok(json!(s))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn captures_are_compulsory_and_chain() {
        let mut board = vec!['.'; 64];
        board[56] = 'r';
        board[49] = 'b';
        board[35] = 'b';
        board[7] = 'b';
        board[62] = 'r';
        let s = json!(State { board: board.into_iter().collect(), ..start() });
        assert_eq!(Checkers.legal(&s), vec![json!({"from": 56, "to": 42})]);
        let s = Checkers.apply(&s, 0, &json!({"from": 56, "to": 42})).unwrap();
        assert_eq!((s["turn"].as_u64(), s["chain"].as_u64()), (Some(0), Some(42)));
        let s = Checkers.apply(&s, 0, &json!({"from": 42, "to": 28})).unwrap();
        assert_eq!(s["turn"], 1);
        assert_eq!(Checkers.legal(&start_value()).len(), 7);
    }

    fn start_value() -> Value {
        Checkers.new_state(2)
    }
}
