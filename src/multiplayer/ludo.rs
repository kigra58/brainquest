//! Ludo for two to six players. Dice are rolled on the server.
use super::rules::BoardGame;
use rand::Rng;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub struct Ludo;

/// Squares per arm of the board. Each arm has a start square and a star, both safe from capture.
const ARM: u8 = 13;

#[derive(Clone, Serialize, Deserialize)]
pub struct State {
    pub tokens: Vec<[i8; 4]>,
    /// Board colour used by each seat.
    pub colors: Vec<u8>,
    pub turn: u8,
    /// The die waiting to be used.
    pub dice: Option<u8>,
    pub rolled: Option<u8>,
    pub sixes: u8,
    pub winner: Option<i8>,
    pub note: String,
}

/// Up to four play on the square board; five or six need the six-armed one.
fn arms(s: &State) -> u8 {
    if s.tokens.len() > 4 {
        6
    } else {
        4
    }
}

/// Token progress: -1 in the yard, 0..=last_track on the track, then 5 home column squares.
fn last_track(s: &State) -> i8 {
    (arms(s) * ARM) as i8 - 2
}

fn home(s: &State) -> i8 {
    last_track(s) + 6
}

fn square(s: &State, color: u8, progress: i8) -> u8 {
    (color * ARM + progress as u8) % (arms(s) * ARM)
}

fn safe(square: u8) -> bool {
    matches!(square % ARM, 0 | 8)
}

fn movable(s: &State, die: u8) -> Vec<usize> {
    let mine = &s.tokens[usize::from(s.turn)];
    (0..4)
        .filter(|&t| match mine[t] {
            -1 => die == 6,
            p => p < home(s) && p + die as i8 <= home(s),
        })
        .collect()
}

fn pass(s: &mut State) {
    s.turn = (s.turn + 1) % s.tokens.len() as u8;
    s.sixes = 0;
    s.dice = None;
}

/// Applies a known die value; split from the random roll so it can be tested.
pub fn roll(s: &mut State, die: u8) {
    s.rolled = Some(die);
    s.note = format!("Rolled {die}");
    s.sixes = if die == 6 { s.sixes + 1 } else { 0 };
    if s.sixes == 3 {
        s.note = "Three sixes in a row: turn lost".into();
        pass(s);
    } else if movable(s, die).is_empty() {
        s.note = format!("Rolled {die}: no move");
        pass(s);
    } else {
        s.dice = Some(die);
    }
}

pub fn move_token(s: &mut State, token: usize) -> Result<(), &'static str> {
    let die = s.dice.ok_or("Roll the die first")?;
    if !movable(s, die).contains(&token) {
        return Err("That token cannot move");
    }
    let seat = usize::from(s.turn);
    let from = s.tokens[seat][token];
    let to = if from < 0 { 0 } else { from + die as i8 };
    s.tokens[seat][token] = to;
    let (goal, last) = (home(s), last_track(s));
    let mut again = die == 6 || to == goal;
    s.note = format!("Moved {die}");
    if (0..=last).contains(&to) {
        let at = square(s, s.colors[seat], to);
        if !safe(at) {
            for other in (0..s.tokens.len()).filter(|&o| o != seat) {
                for t in 0..4 {
                    let p = s.tokens[other][t];
                    if (0..=last).contains(&p) && square(s, s.colors[other], p) == at {
                        s.tokens[other][t] = -1;
                        again = true;
                        s.note = "Captured a token!".into();
                    }
                }
            }
        }
    }
    if s.tokens[seat].iter().all(|&p| p == goal) {
        s.winner = Some(seat as i8);
        s.note = "All tokens home".into();
        s.dice = None;
    } else if again {
        s.dice = None;
    } else {
        pass(s);
    }
    Ok(())
}

pub fn start(seats: u8) -> State {
    let seats = seats.clamp(2, 6);
    State {
        tokens: vec![[-1; 4]; usize::from(seats)],
        // Two players sit opposite each other.
        colors: if seats == 2 { vec![0, 2] } else { (0..seats).collect() },
        turn: 0,
        dice: None,
        rolled: None,
        sixes: 0,
        winner: None,
        note: "Roll a 6 to bring out a token".into(),
    }
}

impl BoardGame for Ludo {
    fn slug(&self) -> &'static str {
        "ludo"
    }

    fn name(&self) -> &'static str {
        "Ludo"
    }

    fn max_seats(&self) -> u8 {
        6
    }

    fn new_state(&self, seats: u8) -> Value {
        json!(start(seats))
    }

    fn legal(&self, state: &Value) -> Vec<Value> {
        let Ok(s) = serde_json::from_value::<State>(state.clone()) else { return vec![] };
        match (s.winner, s.dice) {
            (Some(_), _) => vec![],
            (None, None) => vec![json!({"roll": true})],
            (None, Some(d)) => movable(&s, d).into_iter().map(|t| json!({ "token": t })).collect(),
        }
    }

    fn apply(&self, state: &Value, seat: u8, mv: &Value) -> Result<Value, &'static str> {
        let mut s: State = serde_json::from_value(state.clone()).map_err(|_| "Bad game state")?;
        if s.winner.is_some() {
            return Err("The game is over");
        }
        if s.turn != seat {
            return Err("It is not your turn");
        }
        if mv["roll"].as_bool() == Some(true) {
            if s.dice.is_some() {
                return Err("Move a token first");
            }
            roll(&mut s, rand::thread_rng().gen_range(1..=6));
        } else {
            let token = mv["token"].as_u64().filter(|&t| t < 4).ok_or("Pick a token")?;
            move_token(&mut s, token as usize)?;
        }
        Ok(json!(s))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn needs_a_six_to_leave_the_yard() {
        let mut s = start(2);
        roll(&mut s, 3);
        assert_eq!((s.turn, s.dice), (1, None));
        roll(&mut s, 6);
        move_token(&mut s, 0).unwrap();
        assert_eq!((s.tokens[1][0], s.turn), (0, 1), "a six earns another turn");
    }

    #[test]
    fn captures_off_safe_squares_and_needs_an_exact_finish() {
        let mut s = start(2);
        s.tokens[0][0] = 26; // track square 26 is safe
        s.tokens[0][1] = 27;
        s.turn = 1; // colour 2 starts at square 26
        s.tokens[1][0] = 0;
        roll(&mut s, 1);
        move_token(&mut s, 0).unwrap();
        assert_eq!(s.tokens[0], [26, -1, -1, -1]);
        assert_eq!(s.turn, 1, "a capture earns another turn");

        s.tokens[1] = [54, 56, 56, 56];
        roll(&mut s, 5);
        assert_eq!(s.turn, 0, "overshooting is not a move");
        s.turn = 1;
        roll(&mut s, 2);
        move_token(&mut s, 0).unwrap();
        assert_eq!(s.winner, Some(1));
    }

    #[test]
    fn every_seat_rolls_about_the_same_share_of_sixes() {
        for seats in [2u8, 4, 6] {
            let mut rolls = vec![0u32; usize::from(seats)];
            let mut sixes = rolls.clone();
            for _ in 0..500 {
                let mut state = Ludo.new_state(seats);
                while state["winner"].is_null() {
                    let seat = state["turn"].as_u64().unwrap() as usize;
                    let mv = Ludo.legal(&state).remove(0);
                    state = Ludo.apply(&state, seat as u8, &mv).unwrap();
                    if mv["roll"] == true {
                        rolls[seat] += 1;
                        sixes[seat] += u32::from(state["rolled"] == 6);
                    }
                }
            }
            let percent: Vec<f64> = sixes.iter().zip(&rolls).map(|(&s, &r)| 100.0 * f64::from(s) / f64::from(r)).collect();
            println!("server, {seats} players, sixes per seat: {percent:.2?}");
            assert!(percent.iter().all(|p| (p - 100.0 / 6.0).abs() < 1.0), "{percent:?}");
        }
    }

    #[test]
    fn star_and_start_squares_protect_a_token() {
        for seats in [4u8, 6] {
            let length = seats * ARM;
            for target in (0..length).filter(|&q| safe(q)) {
                // Colour 0 counts from square 0 and colour 1 from square 13.
                let from = (target + length - ARM - 1) % length;
                if from + 1 > length - 2 {
                    continue;
                }
                let mut s = start(seats);
                s.tokens[0][0] = target as i8;
                s.tokens[1][0] = from as i8;
                s.turn = 1;
                roll(&mut s, 1);
                move_token(&mut s, 0).unwrap();
                assert_eq!(s.tokens[0][0], target as i8, "captured on safe square {target}");
            }
        }
    }

    #[test]
    fn five_or_six_players_use_the_longer_board() {
        let mut s = start(6);
        assert_eq!((s.colors.len(), home(&s), last_track(&s)), (6, 82, 76));
        s.turn = 5; // colour 5 starts at square 65, so 20 squares on is square 7
        s.tokens[5][0] = 19;
        s.tokens[0][0] = 7;
        roll(&mut s, 1);
        move_token(&mut s, 0).unwrap();
        assert_eq!((s.tokens[5][0], s.tokens[0][0]), (20, -1), "captured across the wrap");

        s.tokens[5] = [80, 82, 82, 82];
        roll(&mut s, 2);
        move_token(&mut s, 0).unwrap();
        assert_eq!(s.winner, Some(5));
        assert_eq!(home(&start(4)), 56);
    }
}
