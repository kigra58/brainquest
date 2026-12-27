//! Dots and Boxes for two to four players: close a box to claim it and draw again.
use super::rules::BoardGame;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub struct Dots;

/// Boxes per side. Edges 0..30 are horizontal (6 rows of 5), 30..60 vertical (5 rows of 6).
const N: usize = 5;
const EDGES: usize = 2 * N * (N + 1);

#[derive(Serialize, Deserialize)]
struct State {
    /// 0 free, otherwise the seat + 1 that drew or claimed it.
    edges: Vec<u8>,
    boxes: Vec<u8>,
    seats: u8,
    turn: u8,
    last: Option<usize>,
    winner: Option<i8>,
    note: String,
}

fn sides(b: usize) -> [usize; 4] {
    let (r, c) = (b / N, b % N);
    let vertical = N * (N + 1) + r * (N + 1) + c;
    [r * N + c, (r + 1) * N + c, vertical, vertical + 1]
}

impl BoardGame for Dots {
    fn slug(&self) -> &'static str {
        "dots"
    }

    fn name(&self) -> &'static str {
        "Dots and Boxes"
    }

    fn max_seats(&self) -> u8 {
        4
    }

    fn new_state(&self, seats: u8) -> Value {
        json!(State {
            edges: vec![0; EDGES],
            boxes: vec![0; N * N],
            seats: seats.clamp(2, 4),
            turn: 0,
            last: None,
            winner: None,
            note: "Close a box to draw again".into(),
        })
    }

    fn legal(&self, state: &Value) -> Vec<Value> {
        let Ok(s) = serde_json::from_value::<State>(state.clone()) else { return vec![] };
        if s.winner.is_some() {
            return vec![];
        }
        (0..EDGES).filter(|&e| s.edges[e] == 0).map(|e| json!({ "edge": e })).collect()
    }

    fn apply(&self, state: &Value, seat: u8, mv: &Value) -> Result<Value, &'static str> {
        let mut s: State = serde_json::from_value(state.clone()).map_err(|_| "Bad game state")?;
        if s.winner.is_some() {
            return Err("The game is over");
        }
        if s.turn != seat {
            return Err("It is not your turn");
        }
        let e = mv["edge"].as_u64().filter(|&e| e < EDGES as u64).ok_or("Pick a line")? as usize;
        if s.edges[e] != 0 {
            return Err("That line is already drawn");
        }
        s.edges[e] = seat + 1;
        s.last = Some(e);
        let mut claimed = false;
        for b in 0..N * N {
            if s.boxes[b] == 0 && sides(b).iter().all(|&side| s.edges[side] != 0) {
                s.boxes[b] = seat + 1;
                claimed = true;
            }
        }
        s.note = if claimed { "Box claimed, draw again".into() } else { String::new() };
        if !claimed {
            s.turn = (s.turn + 1) % s.seats;
        }
        if !s.boxes.contains(&0) {
            let score: Vec<usize> =
                (1..=s.seats).map(|p| s.boxes.iter().filter(|&&b| b == p).count()).collect();
            let best = score.iter().copied().max().unwrap_or(0);
            let leaders: Vec<usize> = (0..score.len()).filter(|&i| score[i] == best).collect();
            s.winner = Some(if leaders.len() == 1 { leaders[0] as i8 } else { -1 });
            s.note = format!("{best} boxes");
        }
        Ok(json!(s))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closing_a_box_keeps_the_turn_and_the_game_ends() {
        let mut s = Dots.new_state(3);
        for (seat, edge) in [(0, 0), (1, 5), (2, 30), (0, 31)] {
            s = Dots.apply(&s, seat, &json!({ "edge": edge })).unwrap();
        }
        assert_eq!((s["boxes"][0].as_u64(), s["turn"].as_u64()), (Some(1), Some(0)));
        while s["winner"].is_null() {
            let seat = s["turn"].as_u64().unwrap() as u8;
            let mv = Dots.legal(&s)[0].clone();
            s = Dots.apply(&s, seat, &mv).unwrap();
        }
    }
}
