//! Full chess rules: castling, en passant, promotion, mate, stalemate and draws.
use super::rules::BoardGame;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub struct Chess;

const START: &str = "rnbqkbnrpppppppp................................PPPPPPPPRNBQKBNR";

/// Square 0 is a8; upper case pieces are white and move first.
#[derive(Clone, Serialize, Deserialize)]
pub struct State {
    pub board: String,
    pub turn: u8,
    pub castle: String,
    pub ep: Option<usize>,
    pub half: u32,
    pub seen: Vec<String>,
    pub last: Option<[usize; 2]>,
    pub check: bool,
    pub winner: Option<i8>,
    pub note: String,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Move {
    pub from: usize,
    pub to: usize,
    pub promo: Option<u8>,
}

fn owner(p: u8) -> Option<u8> {
    match p {
        b'A'..=b'Z' => Some(0),
        b'a'..=b'z' => Some(1),
        _ => None,
    }
}

fn step(i: usize, dr: isize, dc: isize) -> Option<usize> {
    let (r, c) = ((i / 8) as isize + dr, (i % 8) as isize + dc);
    ((0..8).contains(&r) && (0..8).contains(&c)).then(|| (r * 8 + c) as usize)
}

const KNIGHT: [(isize, isize); 8] =
    [(-2, -1), (-2, 1), (-1, -2), (-1, 2), (1, -2), (1, 2), (2, -1), (2, 1)];
const DIAGONAL: [(isize, isize); 4] = [(-1, -1), (-1, 1), (1, -1), (1, 1)];
const STRAIGHT: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

/// Whether `by` attacks square `at`.
fn attacked(b: &[u8], at: usize, by: u8) -> bool {
    let is = |i: usize, kind: u8| owner(b[i]) == Some(by) && b[i].to_ascii_lowercase() == kind;
    let back = if by == 0 { 1 } else { -1 };
    if [-1, 1].iter().any(|&dc| step(at, back, dc).is_some_and(|i| is(i, b'p'))) {
        return true;
    }
    if KNIGHT.iter().any(|&(r, c)| step(at, r, c).is_some_and(|i| is(i, b'n'))) {
        return true;
    }
    for (dirs, slider) in [(DIAGONAL, b'b'), (STRAIGHT, b'r')] {
        for (dr, dc) in dirs {
            let mut i = at;
            let mut distance = 0;
            while let Some(next) = step(i, dr, dc) {
                i = next;
                distance += 1;
                if b[i] != b'.' {
                    if is(i, slider) || is(i, b'q') || (distance == 1 && is(i, b'k')) {
                        return true;
                    }
                    break;
                }
            }
        }
    }
    false
}

fn in_check(b: &[u8], side: u8) -> bool {
    let king = if side == 0 { b'K' } else { b'k' };
    b.iter().position(|&p| p == king).is_some_and(|i| attacked(b, i, side ^ 1))
}

/// Moves that obey piece movement but may leave the king in check.
fn pseudo(s: &State) -> Vec<Move> {
    let b = s.board.as_bytes();
    let mut out = Vec::new();
    let mut add = |from: usize, to: usize, pawn: bool| {
        if pawn && !(8..56).contains(&to) {
            out.extend(b"qrbn".map(|p| Move { from, to, promo: Some(p) }));
        } else {
            out.push(Move { from, to, promo: None });
        }
    };
    let free = |i: usize| owner(b[i]) != Some(s.turn);
    for from in (0..64).filter(|&i| owner(b[i]) == Some(s.turn)) {
        match b[from].to_ascii_lowercase() {
            b'p' => {
                let (ahead, home) = if s.turn == 0 { (-1, 6) } else { (1, 1) };
                if let Some(one) = step(from, ahead, 0).filter(|&i| b[i] == b'.') {
                    add(from, one, true);
                    if from / 8 == home {
                        if let Some(two) = step(one, ahead, 0).filter(|&i| b[i] == b'.') {
                            add(from, two, true);
                        }
                    }
                }
                for dc in [-1, 1] {
                    if let Some(to) = step(from, ahead, dc) {
                        if owner(b[to]) == Some(s.turn ^ 1) || s.ep == Some(to) {
                            add(from, to, true);
                        }
                    }
                }
            }
            b'n' => {
                for (r, c) in KNIGHT {
                    if let Some(to) = step(from, r, c).filter(|&i| free(i)) {
                        add(from, to, false);
                    }
                }
            }
            b'k' => {
                for (r, c) in DIAGONAL.into_iter().chain(STRAIGHT) {
                    if let Some(to) = step(from, r, c).filter(|&i| free(i)) {
                        add(from, to, false);
                    }
                }
                let (home, short, long, rook) =
                    if s.turn == 0 { (60, 'K', 'Q', b'R') } else { (4, 'k', 'q', b'r') };
                let safe = |i: usize| !attacked(b, i, s.turn ^ 1);
                if from == home && safe(home) {
                    let clear = |list: &[usize]| list.iter().all(|&i| b[i] == b'.');
                    if s.castle.contains(short)
                        && b[home + 3] == rook
                        && clear(&[home + 1, home + 2])
                        && safe(home + 1)
                    {
                        add(from, home + 2, false);
                    }
                    if s.castle.contains(long)
                        && b[home - 4] == rook
                        && clear(&[home - 1, home - 2, home - 3])
                        && safe(home - 1)
                    {
                        add(from, home - 2, false);
                    }
                }
            }
            kind => {
                let dirs: Vec<(isize, isize)> = match kind {
                    b'b' => DIAGONAL.to_vec(),
                    b'r' => STRAIGHT.to_vec(),
                    _ => DIAGONAL.into_iter().chain(STRAIGHT).collect(),
                };
                for (dr, dc) in dirs {
                    let mut i = from;
                    while let Some(to) = step(i, dr, dc).filter(|&t| free(t)) {
                        add(from, to, false);
                        if b[to] != b'.' {
                            break;
                        }
                        i = to;
                    }
                }
            }
        }
    }
    out
}

/// Board, castling and en passant after a move, without judging the result.
fn play(s: &State, m: Move) -> State {
    let mut b = s.board.clone().into_bytes();
    let piece = b[m.from];
    let pawn = piece.eq_ignore_ascii_case(&b'p');
    let capture = b[m.to] != b'.';
    if pawn && s.ep == Some(m.to) {
        b[if s.turn == 0 { m.to + 8 } else { m.to - 8 }] = b'.';
    }
    b[m.to] = match m.promo {
        Some(p) if s.turn == 0 => p.to_ascii_uppercase(),
        Some(p) => p,
        None => piece,
    };
    b[m.from] = b'.';
    if piece.eq_ignore_ascii_case(&b'k') && m.from.abs_diff(m.to) == 2 {
        let (rook_from, rook_to) =
            if m.to > m.from { (m.from + 3, m.from + 1) } else { (m.from - 4, m.from - 1) };
        b[rook_to] = b[rook_from];
        b[rook_from] = b'.';
    }
    let mut castle = s.castle.clone();
    for (square, lost) in [(60, "KQ"), (4, "kq"), (63, "K"), (56, "Q"), (7, "k"), (0, "q")] {
        if m.from == square || m.to == square {
            castle.retain(|c| !lost.contains(c));
        }
    }
    State {
        board: String::from_utf8(b).expect("ascii board"),
        turn: s.turn ^ 1,
        castle,
        ep: (pawn && m.from.abs_diff(m.to) == 16).then_some((m.from + m.to) / 2),
        half: if pawn || capture { 0 } else { s.half + 1 },
        last: Some([m.from, m.to]),
        ..s.clone()
    }
}

pub fn moves(s: &State) -> Vec<Move> {
    pseudo(s).into_iter().filter(|&m| !in_check(play(s, m).board.as_bytes(), s.turn)).collect()
}

fn insufficient(board: &str) -> bool {
    let others: Vec<char> = board.chars().filter(|c| !".kK".contains(*c)).collect();
    others.is_empty() || (others.len() == 1 && "bnBN".contains(others[0]))
}

pub fn start() -> State {
    State {
        board: START.into(),
        turn: 0,
        castle: "KQkq".into(),
        ep: None,
        half: 0,
        seen: vec![],
        last: None,
        check: false,
        winner: None,
        note: String::new(),
    }
}

fn judge(mut next: State) -> State {
    next.check = in_check(next.board.as_bytes(), next.turn);
    if next.half == 0 {
        next.seen.clear();
    }
    let key = format!("{}{}{}{:?}", next.board, next.turn, next.castle, next.ep);
    next.seen.push(key.clone());
    let draw = if moves(&next).is_empty() {
        if next.check {
            next.winner = Some((next.turn ^ 1) as i8);
            next.note = "Checkmate".into();
            None
        } else {
            Some("Stalemate")
        }
    } else if next.half >= 100 {
        Some("Draw by the fifty move rule")
    } else if next.seen.iter().filter(|k| **k == key).count() >= 3 {
        Some("Draw by repetition")
    } else if insufficient(&next.board) {
        Some("Draw: not enough pieces to mate")
    } else {
        None
    };
    if let Some(reason) = draw {
        next.winner = Some(-1);
        next.note = reason.into();
    }
    next
}

fn parse(state: &Value) -> Option<State> {
    serde_json::from_value::<State>(state.clone()).ok().filter(|s| s.board.len() == 64)
}

impl BoardGame for Chess {
    fn slug(&self) -> &'static str {
        "chess"
    }

    fn name(&self) -> &'static str {
        "Chess"
    }

    fn new_state(&self, _: u8) -> Value {
        json!(start())
    }

    fn legal(&self, state: &Value) -> Vec<Value> {
        let Some(s) = parse(state).filter(|s| s.winner.is_none()) else { return vec![] };
        moves(&s)
            .into_iter()
            .map(|m| {
                json!({"from": m.from, "to": m.to, "promo": m.promo.map(|p| (p as char).to_string())})
            })
            .collect()
    }

    fn apply(&self, state: &Value, seat: u8, mv: &Value) -> Result<Value, &'static str> {
        let s = parse(state).ok_or("Bad game state")?;
        if s.winner.is_some() {
            return Err("The game is over");
        }
        if s.turn != seat {
            return Err("It is not your turn");
        }
        let promo = mv["promo"].as_str().and_then(|p| p.bytes().next());
        let chosen = moves(&s)
            .into_iter()
            .find(|m| {
                mv["from"].as_u64() == Some(m.from as u64)
                    && mv["to"].as_u64() == Some(m.to as u64)
                    && (m.promo.is_none() || m.promo == promo.or(Some(b'q')))
            })
            .ok_or("That move is not allowed")?;
        Ok(json!(judge(play(&s, chosen))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Counts leaf positions; the totals are well known reference values.
    fn perft(s: &State, depth: u32) -> u64 {
        if depth == 0 {
            return 1;
        }
        moves(s).into_iter().map(|m| perft(&play(s, m), depth - 1)).sum()
    }

    #[test]
    fn move_generation_matches_reference_counts() {
        assert_eq!([1, 2, 3].map(|d| perft(&start(), d)), [20, 400, 8902]);
        // "Kiwipete": castling both ways, en passant, pins and promotions.
        let tricky = State {
            board: "r...k..rp.ppqpb.bn..pnp....PN....p..P.....N..Q.pPPPBBPPPR...K..R".into(),
            ..start()
        };
        assert_eq!([1, 2].map(|d| perft(&tricky, d)), [48, 2039]);
    }

    #[test]
    fn detects_checkmate() {
        let mut s = Chess.new_state(2);
        for (seat, from, to) in [(0, 53, 45), (1, 12, 28), (0, 54, 38), (1, 3, 39)] {
            s = Chess.apply(&s, seat, &json!({"from": from, "to": to})).unwrap();
        }
        assert_eq!(s["winner"], 1);
        assert_eq!(s["note"], "Checkmate");
    }
}
